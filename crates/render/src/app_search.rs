//! Paint-only app-search content. The field owns its rounded border/clip.
use super::*;
use awl_core::app_search::{COMMANDS, Command};
/// Segoe Fluent Icons codepoint for each search command.
pub fn command_glyph(c: Command) -> u16 {
    match c {
        Command::Calculator => 0xE8EF,
        Command::Compressor => 0xF012,
        Command::Converter => 0xE8AB,
        Command::Wallpaper => 0xE91B,
        Command::QuickBrowse => 0xE774,
        Command::Config => 0xE713,
        Command::Extensions => 0xEA86,
        Command::Update => 0xE895,
        Command::Quit => 0xE7E8,
    }
}
impl Renderer {
    fn fit_search_label(&self, text: &str, width: f32, size: f32) -> Result<String> {
        let key = (width.to_bits(), size.to_bits(), text.to_owned());
        if let Some(fitted) = self.app_search_text_cache.borrow().get(&key) {
            return Ok(fitted.clone());
        }
        let fitted = self.fit_detail_text(text, width * 14. / size)?.0;
        let mut cache = self.app_search_text_cache.borrow_mut();
        if cache.len() >= 256 {
            cache.clear();
        }
        cache.insert(key, fitted.clone());
        Ok(fitted)
    }
    pub(super) fn draw_search_action(
        &self,
        rect: [f32; 4],
        heart: bool,
        mix: f32,
        opacity: f32,
        pulse: f32,
        s: f32,
    ) -> Result<()> {
        unsafe {
            let s = s * (1. + 0.16 * pulse);
            let x = (rect[0] + rect[2]) / 2.;
            let y = (rect[1] + rect[3]) / 2.;
            let p = |a: f32, b: f32| Vector2 {
                X: x + a * s,
                Y: y + b
                    * s
                    * if heart {
                        1.
                    } else {
                        1. - 0.5 * (mix * std::f32::consts::PI).sin()
                    },
            };
            let brush = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.94, (0.65 + 0.35 * mix) * opacity), None)?;
            let path = self.factory.CreatePathGeometry()?;
            let sink = path.Open()?;
            if heart {
                sink.BeginFigure(p(0., 7.), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(-14., -1.),
                    point2: p(-7., -12.),
                    point3: p(0., -4.),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(7., -12.),
                    point2: p(14., -1.),
                    point3: p(0., 7.),
                });
            } else {
                sink.BeginFigure(p(-9., 0.), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(-3., -7.),
                    point2: p(3., -7.),
                    point3: p(9., 0.),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(3., 7.),
                    point2: p(-3., 7.),
                    point3: p(-9., 0.),
                });
            }
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            self.d2d.DrawGeometry(&path, &brush, 1.3 * s, None);
            if heart && mix > 0. {
                let fill = self
                    .d2d
                    .CreateSolidColorBrush(&self.ui_color(0.94, mix * opacity), None)?;
                self.d2d.FillGeometry(&path, &fill, None);
            }
            if !heart {
                self.d2d.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: p(0., 0.),
                        radiusX: 2. * s,
                        radiusY: 2. * s,
                    },
                    &brush,
                );
                if mix > 0. {
                    self.d2d.DrawLine(
                        p(-8., -8.),
                        p(-8. + 16. * mix, -8. + 16. * mix),
                        &brush,
                        1.5 * s,
                        None,
                    );
                }
            }
        }
        Ok(())
    }
    pub(super) fn draw_app_search(&self) -> Result<()> {
        let Some(view) = &self.app_search else {
            return Ok(());
        };
        if let Some(picker) = &view.picker {
            return self.draw_wallpaper_picker(view, picker);
        }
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
            let white = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.94, 1.), None)?;
            let muted = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.94, 0.65), None)?;
            let theme = self.effective_theme();
            let color = std::array::from_fn::<_, 4, _>(|i| {
                if i == 3 {
                    1.
                } else {
                    theme.border[i] * 0.82 + theme.hover[i] * 0.18
                }
            });
            let hover = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: color[0],
                    g: color[1],
                    b: color[2],
                    a: 1.,
                },
                None,
            )?;
            let text =
                |value: &str, r: [f32; 4], size: f32, brush: &ID2D1SolidColorBrush| -> Result<()> {
                    let f = self.text_factory.CreateTextFormat(
                        self.fonts.ui(),
                        self.fonts.ui_set(),
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        size * s,
                        w!("en-US"),
                    )?;
                    f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                    f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                    let value: Vec<u16> = value.encode_utf16().collect();
                    self.d2d.DrawText(
                        &value,
                        &f,
                        &D2D_RECT_F {
                            left: r[0],
                            top: r[1],
                            right: r[2],
                            bottom: r[3],
                        },
                        brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                    Ok(())
                };
            let mark = view.highlight.or_else(|| {
                view.rows
                    .iter()
                    .find(|(i, _)| view.selected == Some(*i))
                    .map(|(_, r)| *r)
            });
            if let Some(mark) = mark {
                self.d2d.PushAxisAlignedClip(
                    &D2D_RECT_F {
                        left: view.bounds[0] + 10. * s,
                        top: view.bounds[1] + 10. * s,
                        right: view.bounds[2] - 10. * s,
                        bottom: view.input[1] - 8. * s,
                    },
                    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
                self.glass(mark, 9., 1., s)?;
                self.d2d.PopAxisAlignedClip();
            }
            let paints = view.paint_rows.clone().unwrap_or_else(|| {
                view.rows
                    .iter()
                    .map(|(i, r)| awl_core::app_search::RowPaint {
                        index: *i,
                        rect: *r,
                        opacity: 1.,
                        favorite: if view.favorites.contains(i) { 1. } else { 0. },
                        hidden: if view.hidden_view { 1. } else { 0. },
                        pulse: 0.,
                    })
                    .collect()
            });
            self.d2d.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: view.bounds[0] + 10. * s,
                    top: view.bounds[1] + 10. * s,
                    right: view.bounds[2] - 10. * s,
                    bottom: view.input[1] - 8. * s,
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            for paint in &paints {
                let index = &paint.index;
                let row = &paint.rect;
                let row_text = self
                    .d2d
                    .CreateSolidColorBrush(&self.ui_color(0.94, paint.opacity), None)?;
                let row_muted = self
                    .d2d
                    .CreateSolidColorBrush(&self.ui_color(0.94, 0.52 * paint.opacity), None)?;
                let command = view
                    .commands
                    .then(|| COMMANDS.get(*index).copied())
                    .flatten();
                if let Some(command) = command {
                    // Icon tile in the app icon's place, with the command glyph.
                    let tile = [
                        row[0] + 8. * s,
                        row[1] + 10. * s,
                        row[0] + 36. * s,
                        row[1] + 38. * s,
                    ];
                    let fill = self
                        .d2d
                        .CreateSolidColorBrush(&self.ui_color(0.94, 0.12 * paint.opacity), None)?;
                    self.d2d.FillRoundedRectangle(&rounded(tile, 8.), &fill);
                    let glyph = String::from_utf16_lossy(&[command_glyph(command)]);
                    self.drawer_text(
                        &glyph,
                        tile,
                        16. * s,
                        false,
                        super::system_drawer::Align::Center,
                        &row_text,
                        true,
                    )?;
                } else if let Some(icon) = self.app_search_icons.get(*index) {
                    let bitmap = self.d2d.CreateBitmap(
                        D2D_SIZE_U {
                            width: icon.size,
                            height: icon.size,
                        },
                        Some(icon.pixels.as_ptr().cast()),
                        icon.size * 4,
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
                    self.d2d.DrawBitmap(
                        &bitmap,
                        Some(&D2D_RECT_F {
                            left: row[0] + 10. * s,
                            top: row[1] + 12. * s,
                            right: row[0] + 34. * s,
                            bottom: row[1] + 36. * s,
                        }),
                        paint.opacity,
                        D2D1_INTERPOLATION_MODE_LINEAR,
                        None,
                        None,
                    );
                }
                let name = match command {
                    Some(c) => Some(c.name()),
                    None => self.app_search_names.get(*index).map(String::as_str),
                };
                if let Some(name) = name {
                    let description = match command {
                        Some(c) => Some(c.description()),
                        None => self
                            .app_search_descriptions
                            .get(*index)
                            .and_then(|d| d.as_deref())
                            .filter(|d| !d.is_empty()),
                    };
                    let name = awl_core::app_search::display_name(name);
                    // AWL_070.md H6: room for the "Coming soon" tag.
                    let soon = command.is_some_and(|c| c.coming_soon());
                    let tag_room = if soon { 30. } else { 0. };
                    let available = ((row[2] - row[0]) / s - 128. - tag_room).max(1.);
                    let name = self.fit_search_label(&name, available, 15.)?;
                    text(
                        &name,
                        [
                            row[0] + 48. * s,
                            row[1] + if description.is_some() { 2. * s } else { 0. },
                            row[2] - 80. * s,
                            if description.is_some() {
                                row[1] + 25. * s
                            } else {
                                row[3]
                            },
                        ],
                        15.,
                        &row_text,
                    )?;
                    if let Some(description) = description {
                        let available = ((row[2] - row[0]) / s - 128. - tag_room).max(1.);
                        let description = self.fit_search_label(description, available, 12.)?;
                        text(
                            &description,
                            [
                                row[0] + 48. * s,
                                row[1] + 24. * s,
                                row[2] - 80. * s,
                                row[3] - 2. * s,
                            ],
                            12.,
                            &row_muted,
                        )?;
                    }
                }
                if command.is_some_and(|c| c.coming_soon()) {
                    let mid = (row[1] + row[3]) / 2.;
                    let tag = [
                        row[2] - 104. * s,
                        mid - 11. * s,
                        row[2] - 12. * s,
                        mid + 11. * s,
                    ];
                    let fill = self
                        .d2d
                        .CreateSolidColorBrush(&self.ui_color(0.94, 0.1 * paint.opacity), None)?;
                    self.d2d.FillRoundedRectangle(&rounded(tag, 11.), &fill);
                    self.drawer_text(
                        "Coming soon",
                        tag,
                        11.5 * s,
                        true,
                        super::system_drawer::Align::Center,
                        &row_muted,
                        false,
                    )?;
                }
                if command.is_some() {
                    continue;
                }
                let buttons = awl_core::app_search::buttons(*row, s);
                self.draw_search_action(
                    buttons[0],
                    true,
                    paint.favorite,
                    paint.opacity,
                    paint.pulse,
                    s,
                )?;
                self.draw_search_action(
                    buttons[1],
                    false,
                    paint.hidden,
                    paint.opacity,
                    paint.pulse,
                    s,
                )?;
            }
            self.d2d.PopAxisAlignedClip();
            if let Some(settings) = &view.settings {
                // Config view (SEARCH_CONFIG.md): a title and two flat switch
                // rows (the second from AWL_CAPTURE_SCREENSHOTS.md).
                text("Config", settings.title, 15., &white)?;
                let fill = self
                    .d2d
                    .CreateSolidColorBrush(&self.ui_color(0.94, 0.06), None)?;
                let switches = [
                    (
                        settings.row,
                        settings.switch,
                        settings.on,
                        "Hide Awl from recordings",
                        if settings.on {
                            "Screenshots and recordings won't show Awl"
                        } else {
                            "Awl shows up in screenshots and recordings"
                        },
                    ),
                    (
                        settings.capture_row,
                        settings.capture_switch,
                        settings.capture_on,
                        "Print Screen opens Awl Capture",
                        if settings.capture_on {
                            "Instead of the Windows Snipping Tool"
                        } else {
                            "Print Screen opens the Windows Snipping Tool"
                        },
                    ),
                    // AWL_070.md H7.
                    (
                        settings.autostart_row,
                        settings.autostart_switch,
                        settings.autostart_on,
                        "Start Awl when you sign in",
                        if settings.autostart_on {
                            "Awl opens with your wallpaper and settings"
                        } else {
                            "Start Awl yourself"
                        },
                    ),
                    // AWL_110.md.
                    (
                        settings.recent_row,
                        settings.recent_switch,
                        settings.recent_on,
                        "Show recent apps",
                        if settings.recent_on {
                            "The dock lists the last 7 apps you opened"
                        } else {
                            "No Recent category in the dock"
                        },
                    ),
                    // AWL_138.
                    (
                        settings.island_row,
                        settings.island_switch,
                        settings.island_on,
                        "Island always on",
                        if settings.island_on {
                            "The island stays up; drag it anywhere"
                        } else {
                            "Shows for music and notifications"
                        },
                    ),
                    (
                        settings.island_top_row,
                        settings.island_top_switch,
                        settings.island_top_on,
                        "Island over fullscreen apps",
                        if settings.island_top_on {
                            "Stays on top of fullscreen windows"
                        } else {
                            "Hides with Awl in fullscreen apps"
                        },
                    ),
                ];
                for (k, (row, track, on, title, description)) in switches.into_iter().enumerate() {
                    if !settings.visible(k) {
                        continue;
                    }
                    self.d2d.FillRoundedRectangle(&rounded(row, 9.), &fill);
                    if settings.focus == k {
                        self.glass(row, 9. * s, 1., s)?;
                    }
                    let label = [row[0] + 16. * s, row[1], track[0] - 12. * s, row[3]];
                    text(
                        title,
                        [label[0], row[1] + 1. * s, label[2], row[1] + 22. * s],
                        15.,
                        &white,
                    )?;
                    let available = ((label[2] - label[0]) / s).max(1.);
                    let description = self.fit_search_label(description, available, 12.)?;
                    text(
                        &description,
                        [label[0], row[1] + 21. * s, label[2], row[3]],
                        12.,
                        &muted,
                    )?;
                    let radius = (track[3] - track[1]) / 2.;
                    let pill = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: track[0],
                            top: track[1],
                            right: track[2],
                            bottom: track[3],
                        },
                        radiusX: radius,
                        radiusY: radius,
                    };
                    let knob_x = if on {
                        track[2] - radius
                    } else {
                        track[0] + radius
                    };
                    let knob = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: knob_x,
                            Y: (track[1] + track[3]) / 2.,
                        },
                        radiusX: radius - 4. * s,
                        radiusY: radius - 4. * s,
                    };
                    if on {
                        self.d2d.FillRoundedRectangle(&pill, &white);
                        self.d2d.FillEllipse(&knob, &hover);
                    } else {
                        self.d2d.DrawRoundedRectangle(&pill, &muted, 1.5 * s, None);
                        self.d2d.FillEllipse(&knob, &muted);
                    }
                }
                // Appearance sliders (CONFIG_SLIDERS.md).
                let rail = self
                    .d2d
                    .CreateSolidColorBrush(&self.ui_color(0.94, 0.18), None)?;
                for (n, r) in settings.sliders.iter().enumerate() {
                    if !settings.visible(n + awl_core::app_search::FIRST_SLIDER_ROW) {
                        continue;
                    }
                    let row = r.row;
                    self.d2d.FillRoundedRectangle(&rounded(row, 9.), &fill);
                    if settings.focus == n + awl_core::app_search::FIRST_SLIDER_ROW {
                        self.glass(row, 9. * s, 1., s)?;
                    }
                    let label = [row[0] + 16. * s, row[1], r.track[0] - 12. * s, row[3]];
                    text(
                        r.slider.label(),
                        [label[0], row[1] + 1. * s, label[2], row[1] + 22. * s],
                        15.,
                        &white,
                    )?;
                    let available = ((label[2] - label[0]) / s).max(1.);
                    let description =
                        self.fit_search_label(r.slider.description(), available, 12.)?;
                    text(
                        &description,
                        [label[0], row[1] + 21. * s, label[2], row[3]],
                        12.,
                        &muted,
                    )?;
                    let t = r.track;
                    let bar = |right: f32| D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: t[0],
                            top: t[1],
                            right,
                            bottom: t[3],
                        },
                        radiusX: (t[3] - t[1]) / 2.,
                        radiusY: (t[3] - t[1]) / 2.,
                    };
                    self.d2d.FillRoundedRectangle(&bar(t[2]), &rail);
                    let x = t[0] + (t[2] - t[0]) * r.fraction.clamp(0., 1.);
                    self.d2d
                        .FillRoundedRectangle(&bar(x.max(t[0] + 1.)), &white);
                    self.d2d.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 {
                                X: x,
                                Y: (t[1] + t[3]) / 2.,
                            },
                            radiusX: 8. * s,
                            radiusY: 8. * s,
                        },
                        &white,
                    );
                    let f = self.text_factory.CreateTextFormat(
                        self.fonts.ui(),
                        self.fonts.ui_set(),
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        13. * s,
                        w!("en-US"),
                    )?;
                    f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_TRAILING)?;
                    f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                    let value: Vec<u16> = r.text.encode_utf16().collect();
                    let v = r.value;
                    self.d2d.DrawText(
                        &value,
                        &f,
                        &D2D_RECT_F {
                            left: v[0],
                            top: v[1],
                            right: v[2],
                            bottom: v[3],
                        },
                        &white,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                // AWL_120 D5: Weather location — the saved place, or the
                // text being typed (with a caret) while editing.
                if settings.visible(awl_core::app_search::WEATHER_ROW) {
                    let row = settings.weather_row;
                    self.d2d.FillRoundedRectangle(&rounded(row, 9.), &fill);
                    if settings.focus == awl_core::app_search::WEATHER_ROW {
                        self.glass(row, 9. * s, 1., s)?;
                    }
                    let label = [row[0] + 16. * s, row[1], row[2] - 16. * s, row[3]];
                    text(
                        "Weather location",
                        [label[0], row[1] + 1. * s, label[2], row[1] + 22. * s],
                        15.,
                        &white,
                    )?;
                    if settings.weather_editing {
                        // AWL_148: an editable line, then how to finish.
                        let r = [label[0], row[1] + 21. * s, label[2], row[3]];
                        let end = self.edit_line(
                            &settings.weather_text,
                            settings.weather_mark,
                            r,
                            12. * s,
                            false,
                            super::text_edit::EditAlign::Leading,
                            &white,
                            s,
                        )?;
                        if end + 40. * s < label[2] {
                            text(
                                "— Enter saves, Esc cancels",
                                [end + 10. * s, r[1], label[2], r[3]],
                                12.,
                                &muted,
                            )?;
                        }
                    }
                    let line = if settings.weather_editing {
                        String::new()
                    } else if settings.weather_text.is_empty() {
                        "Not set — select this row and type a city".to_string()
                    } else {
                        settings.weather_text.clone()
                    };
                    let available = ((label[2] - label[0]) / s).max(1.);
                    let line = self.fit_search_label(&line, available, 12.)?;
                    text(
                        &line,
                        [label[0], row[1] + 21. * s, label[2], row[3]],
                        12.,
                        if settings.weather_editing {
                            &white
                        } else {
                            &muted
                        },
                    )?;
                }
                // AWL_110.md: a thin indicator beside the rows when some
                // are scrolled out of view.
                if settings.scrolls() {
                    let rows: Vec<[f32; 4]> = [
                        settings.row,
                        settings.capture_row,
                        settings.autostart_row,
                        settings.recent_row,
                        settings.island_row,
                        settings.island_top_row,
                    ]
                    .into_iter()
                    .chain(settings.sliders.iter().map(|r| r.row))
                    .chain([settings.weather_row])
                    .filter(|r| !r[1].is_nan())
                    .collect();
                    if let (Some(top), Some(bottom), Some(right)) = (
                        rows.iter().map(|r| r[1]).reduce(f32::min),
                        rows.iter().map(|r| r[3]).reduce(f32::max),
                        rows.iter().map(|r| r[2]).reduce(f32::max),
                    ) {
                        let total = awl_core::app_search::SETTINGS_ROWS as f32;
                        let span = bottom - top;
                        let x = right + 4. * s;
                        let bar = |from: f32, to: f32| D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: x,
                                top: top + span * from,
                                right: x + 3. * s,
                                bottom: top + span * to,
                            },
                            radiusX: 1.5 * s,
                            radiusY: 1.5 * s,
                        };
                        self.d2d.FillRoundedRectangle(&bar(0., 1.), &rail);
                        self.d2d.FillRoundedRectangle(
                            &bar(
                                settings.first as f32 / total,
                                (settings.first + settings.shown) as f32 / total,
                            ),
                            &muted,
                        );
                    }
                }
            }
            if let Some(calc) = &view.calculator {
                self.draw_calculator(calc, s, &white, &muted, &hover)?;
            }
            if let Some(tool) = &view.tool {
                self.draw_tool(tool, s, &white, &muted, &hover)?;
            }
            if let Some(browse) = &view.browse {
                self.draw_browse(browse, &white, &muted)?;
            }
            if let Some(ext) = &view.extensions {
                self.draw_extensions(ext, s, &white, &muted)?;
            }
            if view.rows.is_empty()
                && view.settings.is_none()
                && view.calculator.is_none()
                && view.tool.is_none()
                && view.browse.is_none()
                && view.extensions.is_none()
            {
                text(
                    if view.commands {
                        "No matching commands"
                    } else if view.loading {
                        "Loading applications…"
                    } else {
                        if view.hidden_view {
                            "No hidden applications"
                        } else {
                            "No matching applications"
                        }
                    },
                    [
                        view.bounds[0] + 24. * s,
                        view.bounds[1] + 24. * s,
                        view.bounds[2] - 24. * s,
                        view.input[1] - 36. * s,
                    ],
                    14.,
                    &muted,
                )?;
            }
            if let Some(error) = &view.error {
                text(
                    error,
                    [
                        view.input[0] + 4. * s,
                        view.input[1] - 30. * s,
                        view.input[2] - 4. * s,
                        view.input[1] - 6. * s,
                    ],
                    12.,
                    &muted,
                )?;
            } else if view.hidden_view {
                text(
                    "Hidden apps — click an eye to restore",
                    [
                        view.input[0] + 4. * s,
                        view.input[1] - 30. * s,
                        view.input[2] - 4. * s,
                        view.input[1] - 6. * s,
                    ],
                    12.,
                    &muted,
                )?;
            }
            let input = self.d2d.CreateSolidColorBrush(
                &if view.focused {
                    self.hover_color(0.48)
                } else {
                    self.frost_color(0.13, 0, 0.)
                },
                None,
            )?;
            self.d2d
                .FillRoundedRectangle(&rounded(view.input, 12.), &input);
            if !view.commands
                && view.settings.is_none()
                && view.calculator.is_none()
                && view.tool.is_none()
                && view.browse.is_none()
                && view.extensions.is_none()
            {
                self.draw_search_action(
                    view.hidden_button(),
                    false,
                    view.hidden_mix
                        .unwrap_or(if view.hidden_view { 1. } else { 0. }),
                    1.,
                    0.,
                    s,
                )?;
            }
            let x = view.input[0] + 17. * s;
            let y = (view.input[1] + view.input[3]) / 2.;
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
                    Y: y + 3. * s,
                },
                Vector2 {
                    X: x + 7. * s,
                    Y: y + 7. * s,
                },
                &muted,
                1.3 * s,
                None,
            );
            // The Config view shows how to leave it instead of the query.
            let hint = view.query.is_empty() || view.settings.is_some();
            let query = if view.settings.is_some() {
                "Backspace to go back"
            } else if view.calculator.is_some() && view.query.is_empty() {
                "Type a sum, like (2+3)×4² — Backspace to go back"
            } else if let Some(tool) = view.tool.as_ref().filter(|_| view.query.is_empty()) {
                &tool.hint
            } else if view.browse.is_some() && view.query.is_empty() {
                awl_core::browse::PLACEHOLDER
            } else if view.extensions.is_some() && view.query.is_empty() {
                awl_core::extensions::PLACEHOLDER
            } else if view.query.is_empty() {
                awl_core::app_search::PLACEHOLDER
            } else {
                &view.query
            };
            let clip = D2D_RECT_F {
                left: view.input[0] + 34. * s,
                top: view.input[1],
                right: view.input[2] - 44. * s,
                bottom: view.input[3],
            };
            if !hint {
                // AWL_148: the caret where it is, the selection lit, and
                // long text scrolled to keep the caret in view.
                let mark = view.mark.filter(|_| view.focused && view.settings.is_none());
                self.edit_line(
                    query,
                    mark,
                    [clip.left, clip.top, clip.right, clip.bottom],
                    14. * s,
                    false,
                    super::text_edit::EditAlign::Leading,
                    &white,
                    s,
                )?;
            } else {
                let format = self.text_factory.CreateTextFormat(
                    self.fonts.ui(),
                    self.fonts.ui_set(),
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    14. * s,
                    w!("en-US"),
                )?;
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                let value: Vec<u16> = query.encode_utf16().collect();
                let layout = self.text_factory.CreateTextLayout(
                    &value,
                    &format,
                    32768. * s,
                    clip.bottom - clip.top,
                )?;
                let mut metrics = DWRITE_TEXT_METRICS::default();
                layout.GetMetrics(&mut metrics)?;
                let width = if hint {
                    0.
                } else {
                    metrics.widthIncludingTrailingWhitespace
                };
                let scroll = if view.focused {
                    (width - (clip.right - clip.left) + 4. * s).max(0.)
                } else {
                    0.
                };
                self.d2d
                    .PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                self.d2d.DrawTextLayout(
                    Vector2 {
                        X: clip.left - scroll,
                        Y: clip.top,
                    },
                    &layout,
                    if hint { &muted } else { &white },
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                );
                if view.focused && view.settings.is_none() {
                    // Steady native-style insertion mark: no idle blink timer or redraw.
                    let x = (clip.left + width - scroll + 1. * s).min(clip.right - 1. * s);
                    self.d2d.DrawLine(
                        Vector2 {
                            X: x,
                            Y: y - 9. * s,
                        },
                        Vector2 {
                            X: x,
                            Y: y + 9. * s,
                        },
                        &white,
                        1. * s,
                        None,
                    );
                }
                self.d2d.PopAxisAlignedClip();
            }
        }
        Ok(())
    }
    /// Compressor and Converter (AWL_130.md): title, tabs, rows, the
    /// result display and the button.
    unsafe fn draw_tool(
        &self,
        tool: &awl_core::tools::ToolView,
        s: f32,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
        accent: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        use super::system_drawer::Align;
        use awl_core::tools::{Focus, RowKind, TABS, ToolHit};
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
        let fit = |text: &str, r: [f32; 4], size: f32| -> Result<String> {
            self.fit_search_label(text, ((r[2] - r[0]) / s).max(1.), size)
        };
        unsafe {
            let plain = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.94, 0.06), None)?;
            let op = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.94, 0.12), None)?;
            let lit = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.94, 0.22), None)?;
            let warn = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.98,
                    g: 0.72,
                    b: 0.45,
                    a: 1.,
                },
                None,
            )?;
            let hovered = |h: ToolHit| match (tool.hovered, h) {
                (Some(ToolHit::Track(a, _)), ToolHit::Track(b, _)) => a == b,
                (Some(a), b) => a == b,
                _ => false,
            };
            self.drawer_text(
                tool.tool.title(),
                tool.title,
                15. * s,
                true,
                Align::Leading,
                white,
                false,
            )?;
            for (t, r) in tool.tabs.iter().enumerate() {
                let on = TABS[t] == tool.tool.tab;
                let fill = if on {
                    white
                } else if hovered(ToolHit::Tab(t)) {
                    &lit
                } else {
                    &op
                };
                self.d2d.FillRoundedRectangle(&rounded(*r, 10.), fill);
                if on && tool.focus == Focus::Tabs {
                    self.glass(*r, 10. * s, 1., s)?;
                }
                self.drawer_text(
                    TABS[t].name(),
                    *r,
                    13.5 * s,
                    on,
                    Align::Center,
                    if on { accent } else { white },
                    false,
                )?;
            }
            for (n, row) in tool.rows.iter().enumerate() {
                let r = row.rect;
                let file_hover = row.kind == RowKind::File && hovered(ToolHit::Row(n));
                self.d2d
                    .FillRoundedRectangle(&rounded(r, 9.), if file_hover { &lit } else { &plain });
                if tool.focus == Focus::Row(n) || tool.searching == Some(n) {
                    self.glass(r, 9. * s, 1., s)?;
                }
                let label = [
                    r[0] + 16. * s,
                    r[1],
                    row.value_rect[0].min(r[2]) - 8. * s,
                    r[3],
                ];
                self.drawer_text(
                    &row.label,
                    label,
                    14. * s,
                    false,
                    Align::Leading,
                    white,
                    false,
                )?;
                match row.kind {
                    RowKind::Choice => {
                        for (h, a, glyph) in [
                            (ToolHit::Prev(n), row.prev, 0xE76Bu16),
                            (ToolHit::Next(n), row.next, 0xE76C),
                        ] {
                            if hovered(h) {
                                self.d2d.FillRoundedRectangle(&rounded(a, 8.), &lit);
                            }
                            let g = String::from_utf16_lossy(&[glyph]);
                            self.drawer_text(&g, a, 11. * s, false, Align::Center, muted, true)?;
                        }
                        let v = fit(&row.value, row.value_rect, 13.5)?;
                        self.drawer_text(
                            &v,
                            row.value_rect,
                            13.5 * s,
                            true,
                            Align::Center,
                            white,
                            false,
                        )?;
                    }
                    RowKind::Slider => {
                        let t = row.track;
                        let radius = (t[3] - t[1]) / 2.;
                        self.d2d.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: t[0],
                                    top: t[1],
                                    right: t[2],
                                    bottom: t[3],
                                },
                                radiusX: radius,
                                radiusY: radius,
                            },
                            &lit,
                        );
                        let x = t[0] + (t[2] - t[0]) * row.fraction.clamp(0., 1.);
                        self.d2d.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: t[0],
                                    top: t[1],
                                    right: x.max(t[0] + 2. * radius),
                                    bottom: t[3],
                                },
                                radiusX: radius,
                                radiusY: radius,
                            },
                            white,
                        );
                        let knob = if hovered(ToolHit::Track(n, 0.)) {
                            9.
                        } else {
                            8.
                        } * s;
                        self.d2d.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: Vector2 {
                                    X: x,
                                    Y: (t[1] + t[3]) / 2.,
                                },
                                radiusX: knob,
                                radiusY: knob,
                            },
                            white,
                        );
                        self.drawer_text(
                            &row.value,
                            row.value_rect,
                            13. * s,
                            false,
                            Align::Trailing,
                            white,
                            false,
                        )?;
                    }
                    RowKind::File => {
                        let v = fit(&row.value, row.value_rect, 13.)?;
                        self.drawer_text(
                            &v,
                            row.value_rect,
                            13. * s,
                            false,
                            Align::Trailing,
                            muted,
                            false,
                        )?;
                    }
                }
            }
            let d = tool.display;
            self.d2d.FillRoundedRectangle(&rounded(d, 12.), &plain);
            let inner = [d[0] + 14. * s, d[1], d[2] - 14. * s, d[3]];
            let split = d[1] + (d[3] - d[1]) * 0.58;
            // AWL_131.md: type to find lists matches in the display.
            for (k, (label, r)) in tool.matches.iter().enumerate() {
                let on = k == tool.match_selected;
                if on {
                    self.d2d.FillRoundedRectangle(&rounded(*r, 8.), &lit);
                } else if hovered(ToolHit::Match(k)) {
                    self.d2d.FillRoundedRectangle(&rounded(*r, 8.), &op);
                }
                let text_rect = [r[0] + 10. * s, r[1], r[2] - 10. * s, r[3]];
                let label = fit(label, text_rect, 13.5)?;
                self.drawer_text(
                    &label,
                    text_rect,
                    13.5 * s,
                    on,
                    Align::Leading,
                    white,
                    false,
                )?;
            }
            let headline = fit(&tool.headline, inner, 19.)?;
            self.drawer_text(
                &headline,
                [inner[0], d[1] + 2. * s, inner[2], split],
                19. * s,
                true,
                Align::Leading,
                white,
                false,
            )?;
            let detail = fit(&tool.detail, inner, 12.5)?;
            let detail_rect = if tool.searching.is_some() {
                inner
            } else {
                [inner[0], split - 2. * s, inner[2], d[3] - 4. * s]
            };
            self.drawer_text(
                &detail,
                detail_rect,
                12.5 * s,
                false,
                Align::Leading,
                if tool.warning { &warn } else { muted },
                false,
            )?;
            if let Some(b) = tool.button {
                let busy = tool.progress.is_some();
                let fill = if busy {
                    &op
                } else if hovered(ToolHit::Button) {
                    &lit
                } else {
                    white
                };
                self.d2d.FillRoundedRectangle(&rounded(b, 11.), fill);
                if let Some(p) = tool.progress {
                    let right = b[0] + (b[2] - b[0]) * p.clamp(0., 1.);
                    self.d2d.PushAxisAlignedClip(
                        &D2D_RECT_F {
                            left: b[0],
                            top: b[1],
                            right,
                            bottom: b[3],
                        },
                        D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    );
                    self.d2d.FillRoundedRectangle(&rounded(b, 11.), &lit);
                    self.d2d.PopAxisAlignedClip();
                }
                if tool.focus == Focus::Button {
                    self.glass(b, 11. * s, 1., s)?;
                }
                let ink = if busy || hovered(ToolHit::Button) {
                    white
                } else {
                    accent
                };
                self.drawer_text(
                    &tool.button_text,
                    b,
                    14. * s,
                    true,
                    Align::Center,
                    ink,
                    false,
                )?;
            }
        }
        Ok(())
    }
    /// The Calculator (AWL_070.md): the display and the keypad.
    unsafe fn draw_calculator(
        &self,
        calc: &awl_core::app_search::CalculatorView,
        s: f32,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
        accent: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        use super::system_drawer::Align;
        use awl_core::calculator::Key;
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
        unsafe {
            let d = calc.display;
            let pad = 10. * s;
            self.drawer_text(
                &calc.previous,
                [d[0] + pad, d[1], d[2] - pad, d[1] + 22. * s],
                12.5 * s,
                false,
                Align::Trailing,
                muted,
                false,
            )?;
            let red = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.96,
                    g: 0.55,
                    b: 0.5,
                    a: 1.,
                },
                None,
            )?;
            let size = if calc.answer.chars().count() > 16 {
                20.
            } else {
                28.
            };
            self.drawer_text(
                &calc.answer,
                [d[0] + pad, d[1] + 18. * s, d[2] - pad, d[3]],
                (if calc.error { 18. } else { size }) * s,
                true,
                Align::Trailing,
                if calc.error { &red } else { white },
                false,
            )?;
            let plain = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.94, 0.07), None)?;
            let op = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.94, 0.13), None)?;
            let lit = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.94, 0.22), None)?;
            for &(key, r) in &calc.keys {
                let equals = key == Key::Equals;
                let fill = if equals {
                    white
                } else if calc.hovered == Some(key) {
                    &lit
                } else if key.is_digit() {
                    &plain
                } else {
                    &op
                };
                self.d2d.FillRoundedRectangle(&rounded(r, 9.), fill);
                if calc.pressed == Some(key) {
                    self.glass(r, 9. * s, 1., s)?;
                }
                let ink = if equals { accent } else { white };
                if key == Key::Back {
                    let glyph = String::from_utf16_lossy(&[0xE750]);
                    self.drawer_text(&glyph, r, 15. * s, false, Align::Center, ink, true)?;
                } else {
                    self.drawer_text(
                        key.label(),
                        r,
                        (if key.is_digit() { 17. } else { 16. }) * s,
                        !key.is_digit(),
                        Align::Center,
                        ink,
                        false,
                    )?;
                }
            }
        }
        Ok(())
    }
}
