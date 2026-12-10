//! Right-edge system drawer drawing (RIGHT_SYSTEM_PANEL.md slice 2). Draws into
//! the existing right strip from a CPU-geometry `DrawerView`; no new surface.
use super::*;
use awl_core::panel_pages::{ButtonView, PageView};
use awl_core::system_panel::{DrawerView, FeedState, Setting, Tab, TileView, Value};

/// Segoe Fluent Icons / Segoe MDL2 Assets codepoint for each setting.
pub fn glyph(s: Setting) -> u16 {
    use Setting::*;
    match s {
        Wifi => 0xE701,
        Bluetooth => 0xE702,
        Battery => 0xE83F,
        Power => 0xE7E8,
        Volume => 0xE767,
        Brightness => 0xE706,
        Hotspot => 0xE704,
        Cellular => 0xEC05,
        Airplane => 0xE709,
        Ethernet => 0xE839,
        Vpn => 0xE705,
        Proxy => 0xE774,
        Cast => 0xE703,
        ProjectToPc => 0xEBC6,
        DisplayLayout | Displays => 0xE7F4,
        NightLight => 0xE708,
        Storage => 0xEDA2,
        NearbySharing => 0xE72D,
        Notifications => 0xEA8F,
        DoNotDisturb => 0xE708,
        Accessibility => 0xE776,
        Camera => 0xE722,
        Microphone => 0xE720,
        Location => 0xE81D,
        Printers => 0xE749,
        OtherDevices => 0xE772,
        Mouse => 0xE962,
        Touchpad => 0xEFA5,
        Keyboard => 0xE765,
        Language => 0xE8C1,
        DateTime => 0xE823,
        Personalization => 0xE771,
        Apps => 0xE71D,
        DefaultApps => 0xE7AC,
        Accounts => 0xE77B,
        WindowsUpdate => 0xE895,
        AllSettings => 0xE713,
    }
}
const BELL_OFF: u16 = 0xEA8F;
const CHEVRON: u16 = 0xE76C;

#[derive(Clone, Copy)]
pub(super) enum Align {
    Leading,
    Center,
    Trailing,
}

impl Renderer {
    pub(super) fn drawer_for_band(&self, band: Rect) -> Option<DrawerView> {
        self.system_drawer
            .as_ref()
            .filter(|v| {
                v.rect[0] < band.right() as f32
                    && v.rect[2] > band.x as f32
                    && v.rect[1] < band.bottom() as f32
                    && v.rect[3] > band.y as f32
            })
            .cloned()
    }
    /// One line of text clipped to `r` with an ellipsis.
    pub(super) unsafe fn drawer_text(
        &self,
        text: &str,
        r: [f32; 4],
        size: f32,
        semibold: bool,
        align: Align,
        brush: &ID2D1SolidColorBrush,
        icon_font: bool,
    ) -> Result<()> {
        unsafe {
            // AWL_149: a pack's picture for this icon.
            if icon_font {
                if let Some(image) = self.fonts.image_for(text) {
                    return self.icon_image(image, r, size, !matches!(align, Align::Leading));
                }
            }
            let format = self.text_factory.CreateTextFormat(
                if icon_font { self.fonts.icons() } else { self.fonts.ui() },
                if icon_font { self.fonts.icon_set() } else { self.fonts.ui_set() },
                if semibold {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                },
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-US"),
            )?;
            format.SetTextAlignment(match align {
                Align::Leading => DWRITE_TEXT_ALIGNMENT_LEADING,
                Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                Align::Trailing => DWRITE_TEXT_ALIGNMENT_TRAILING,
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
            let wide: Vec<u16> = text.encode_utf16().collect();
            self.d2d.DrawText(
                &wide,
                &format,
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
        }
    }
    /// Setting icon glyph centred in `r`.
    pub(super) unsafe fn setting_glyph(
        &self,
        s: Setting,
        r: [f32; 4],
        size: f32,
        brush: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        let text = String::from_utf16_lossy(&[glyph(s)]);
        unsafe { self.drawer_text(&text, r, size, false, Align::Center, brush, true) }
    }
    pub(super) fn draw_system_drawer(&self) -> Result<()> {
        let Some(view) = &self.system_drawer else {
            return Ok(());
        };
        unsafe {
            let s = view.scale;
            let brush = |v: f32, a: f32| self.d2d.CreateSolidColorBrush(&self.ui_color(v, a), None);
            let accent = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.53,
                    g: 0.65,
                    b: 0.69,
                    a: 1.,
                },
                None,
            )?;
            let on_accent = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.043,
                    g: 0.07,
                    b: 0.08,
                    a: 1.,
                },
                None,
            )?;
            let shadow = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.,
                    g: 0.,
                    b: 0.,
                    a: 0.45,
                },
                None,
            )?;
            let lifted = brush(0.06, 1.)?;
            let ink = brush(0.92, 1.)?;
            let soft = brush(0.92, 0.82)?;
            let muted = brush(0.92, 0.58)?;
            let surface = brush(0.92, 0.06)?;
            let raised = brush(0.92, 0.10)?;
            let hover = brush(0.92, 0.06)?;
            let edge = brush(0.92, 0.09)?;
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
            // Draw `f` with a brush at a temporary opacity.
            let faded = |b: &ID2D1SolidColorBrush,
                         a: f32,
                         f: &dyn Fn(&ID2D1SolidColorBrush) -> Result<()>|
             -> Result<()> {
                if a <= 0. {
                    return Ok(());
                }
                b.SetOpacity(a.min(1.));
                let r = f(b);
                b.SetOpacity(1.);
                r
            };
            // Lighter inner panel; the black frame around it reads as a border.
            let panel = self
                .d2d
                .CreateSolidColorBrush(&self.frost_color(0.105, 0, 0.), None)?;
            self.d2d
                .FillRoundedRectangle(&rounded(view.panel, 14. * s), &panel);
            if view.ext_page.is_none() {
                self.d2d
                    .FillRoundedRectangle(&rounded(view.tab_pill, 9. * s), &raised);
            }
            for (i, &r) in view.tabs.iter().enumerate() {
                let tab = if i == 0 {
                    Tab::Notifications
                } else {
                    Tab::Configuration
                };
                let active = view.tab == tab;
                self.drawer_text(
                    if i == 0 { "Notifications" } else { "System" },
                    [r[0] + 8. * s, r[1], r[2] - 8. * s, r[3]],
                    13. * s,
                    active,
                    Align::Center,
                    if active { &ink } else { &muted },
                    false,
                )?;
            }
            // AWL_152: extension pages: their row, and the page showing.
            for (r, title, active) in &view.ext_tabs {
                if *active {
                    self.d2d.FillRoundedRectangle(&rounded(*r, 8. * s), &raised);
                }
                self.drawer_text(
                    title,
                    [r[0] + 6. * s, r[1], r[2] - 6. * s, r[3]],
                    12. * s,
                    *active,
                    Align::Center,
                    if *active { &ink } else { &muted },
                    false,
                )?;
            }
            if let Some(page) = &view.ext_page {
                let dark = brush(0.06, 0.96)?;
                return self.paint_ext_section(page, &ink, &muted, &raised, &accent, &dark);
            }
            let vp = view.viewport;
            // AWL_155: a game-maker game.
            if view.tab == Tab::Notifications
                && let Some(game) = &view.custom
            {
                if game.dot {
                    let t = view.tabs[0];
                    let dot = self.solid(0.95, 0.47, 0.38, 1.)?;
                    self.d2d.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: t[2] - 10. * s, Y: t[1] + 9. * s },
                            radiusX: 3.5 * s,
                            radiusY: 3.5 * s,
                        },
                        &dot,
                    );
                }
                self.draw_custom(
                    game,
                    &super::runner::RunnerInk { ink: &ink, muted: &muted, raised: &raised, hover: &hover, accent: &accent },
                )?;
                return Ok(());
            }
            // AWL_146: Awl Snake, and the same dot by the tab.
            if view.tab == Tab::Notifications
                && let Some(game) = &view.snake
            {
                if game.dot {
                    let t = view.tabs[0];
                    let dot = self.solid(0.95, 0.47, 0.38, 1.)?;
                    self.d2d.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: t[2] - 10. * s, Y: t[1] + 9. * s },
                            radiusX: 3.5 * s,
                            radiusY: 3.5 * s,
                        },
                        &dot,
                    );
                }
                self.draw_snake(
                    game,
                    &super::runner::RunnerInk {
                        ink: &ink,
                        muted: &muted,
                        raised: &raised,
                        hover: &hover,
                        accent: &accent,
                    },
                )?;
                return Ok(());
            }
            // Awl Runner (AWL_RUNNER.md): the idle scene or the game, and a
            // dot by the tab when notifications came in while playing.
            if view.tab == Tab::Notifications
                && let Some(game) = &view.runner
            {
                if game.dot {
                    let t = view.tabs[0];
                    let dot = self.solid(0.95, 0.47, 0.38, 1.)?;
                    self.d2d.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 {
                                X: t[2] - 10. * s,
                                Y: t[1] + 9. * s,
                            },
                            radiusX: 3.5 * s,
                            radiusY: 3.5 * s,
                        },
                        &dot,
                    );
                }
                self.draw_runner(
                    game,
                    &super::runner::RunnerInk {
                        ink: &ink,
                        muted: &muted,
                        raised: &raised,
                        hover: &hover,
                        accent: &accent,
                    },
                )?;
                return Ok(());
            }
            if view.tab == Tab::Notifications
                && view.feed == FeedState::Ready
                && let Some(list) = &view.feed_list
            {
                let card = brush(0.92, 0.07)?;
                self.draw_notification_list(
                    list,
                    s,
                    &super::notification_list::ListBrushes {
                        ink: &ink,
                        muted: &muted,
                        card: &card,
                        raised: &raised,
                        hover: &hover,
                        accent: &accent,
                        on_accent: &on_accent,
                    },
                )?;
                return Ok(());
            }
            if view.tab == Tab::Notifications {
                // Message and button positions come from the core layout
                // (NOTIFICATION_ACCESS.md), so hit-testing and drawing agree.
                let [cx, cy] = view.feed_center;
                let icon = String::from_utf16_lossy(&[BELL_OFF]);
                self.drawer_text(
                    &icon,
                    [cx - 20. * s, cy - 20. * s, cx + 20. * s, cy + 20. * s],
                    24. * s,
                    false,
                    Align::Center,
                    &muted,
                    true,
                )?;
                let (title, detail) = match view.feed {
                    FeedState::NotEnabled => (
                        "Notification access not enabled",
                        "Register Awl's Windows identity first.",
                    ),
                    FeedState::Ask => (
                        "Show your notifications here",
                        "Windows will ask you to allow access.",
                    ),
                    FeedState::Asking => ("Waiting for Windows", "Answer the Windows prompt."),
                    FeedState::Allowed => (
                        "Notification access allowed",
                        "The notification list comes next.",
                    ),
                    FeedState::Loading => ("Loading notifications", ""),
                    FeedState::Empty => ("No notifications", ""),
                    FeedState::Denied => (
                        "Notification access denied",
                        "Allow Awl in Windows Settings.",
                    ),
                    FeedState::Unavailable => (
                        "Notifications unavailable",
                        "Windows notification access is not available.",
                    ),
                    FeedState::Ready => ("", ""),
                };
                self.drawer_text(
                    title,
                    [vp[0], cy + 26. * s, vp[2], cy + 46. * s],
                    13. * s,
                    true,
                    Align::Center,
                    &ink,
                    false,
                )?;
                self.drawer_text(
                    detail,
                    [vp[0], cy + 46. * s, vp[2], cy + 64. * s],
                    11. * s,
                    false,
                    Align::Center,
                    &muted,
                    false,
                )?;
                if let Some(label) = view.feed.button() {
                    let b = view.feed_button;
                    let pill = rounded(b, (b[3] - b[1]) / 2.);
                    self.d2d.FillRoundedRectangle(&pill, &accent);
                    if view.feed_button_hover {
                        self.glass(b, (b[3] - b[1]) / 2., 1., s)?;
                    }
                    self.drawer_text(label, b, 13. * s, true, Align::Center, &on_accent, false)?;
                }
                return Ok(());
            }
            let chevron = String::from_utf16_lossy(&[CHEVRON]);
            // One tile, tray (`big`) or quick state tile, from its eased state.
            let draw_tile = |tile: &TileView, big: bool| -> Result<()> {
                let r = tile.rect;
                let (body, radius) = if big { (r, 16. * s) } else { (r, 14. * s) };
                if tile.dragging {
                    let lift = [
                        body[0] + 2. * s,
                        body[1] + 5. * s,
                        body[2] + 2. * s,
                        body[3] + 5. * s,
                    ];
                    self.d2d
                        .FillRoundedRectangle(&rounded(lift, radius), &shadow);
                    // Opaque tile (pill and label) so nothing underneath shows through.
                    self.d2d.FillRoundedRectangle(&rounded(r, radius), &lifted);
                    self.d2d
                        .FillRoundedRectangle(&rounded(body, radius), &raised);
                }
                self.d2d
                    .FillRoundedRectangle(&rounded(body, radius), &surface);
                self.glass(body, radius, tile.hover, s)?;
                let lit = tile.lit;
                let (glyph_box, glyph_size) = if big {
                    let cx = (r[0] + r[2]) / 2.;
                    let top = r[1] + 14. * s;
                    let disc = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: cx,
                            Y: top + 20. * s,
                        },
                        radiusX: 20. * s,
                        radiusY: 20. * s,
                    };
                    self.d2d.FillEllipse(&disc, &raised);
                    faded(&accent, lit, &|b| {
                        self.d2d.FillEllipse(&disc, b);
                        Ok(())
                    })?;
                    ([cx - 20. * s, top, cx + 20. * s, top + 40. * s], 16. * s)
                } else {
                    // The whole state tile turns accent when on.
                    faded(&accent, lit, &|b| {
                        self.d2d.FillRoundedRectangle(&rounded(body, radius), b);
                        Ok(())
                    })?;
                    (
                        [
                            r[0] + 10. * s,
                            r[1] + 9. * s,
                            r[0] + 34. * s,
                            r[1] + 33. * s,
                        ],
                        16. * s,
                    )
                };
                faded(&soft, 1. - lit, &|b| {
                    self.setting_glyph(tile.setting, glyph_box, glyph_size, b)
                })?;
                faded(&on_accent, lit, &|b| {
                    self.setting_glyph(tile.setting, glyph_box, glyph_size, b)
                })?;
                let outline = tile.target.max(if tile.dragging { 1. } else { 0. });
                faded(&accent, outline, &|b| {
                    self.d2d
                        .DrawRoundedRectangle(&rounded(body, radius), b, 2. * s, None);
                    Ok(())
                })?;
                if big {
                    let top = r[1] + 14. * s;
                    self.drawer_text(
                        tile.setting.label(),
                        [r[0] + 6. * s, top + 46. * s, r[2] - 6. * s, top + 64. * s],
                        12.5 * s,
                        true,
                        Align::Center,
                        &ink,
                        false,
                    )?;
                    self.drawer_text(
                        &tile.value.caption(tile.setting),
                        [r[0] + 6. * s, top + 64. * s, r[2] - 6. * s, top + 80. * s],
                        11.5 * s,
                        false,
                        Align::Center,
                        if matches!(tile.value, Value::Toggle { fallback: true, .. }) {
                            &accent
                        } else {
                            &muted
                        },
                        false,
                    )?;
                } else {
                    let opens = matches!(
                        tile.value,
                        Value::OpenSettings | Value::Toggle { fallback: true, .. }
                    );
                    let label = [
                        r[0] + 12. * s,
                        r[1] + 38. * s,
                        r[2] - 10. * s,
                        r[1] + 56. * s,
                    ];
                    let state = [
                        r[0] + 12. * s,
                        r[1] + 55. * s,
                        r[2] - 10. * s,
                        r[1] + 71. * s,
                    ];
                    let caption = tile.value.caption(tile.setting);
                    for (b, a) in [(&ink, 1. - lit), (&on_accent, lit)] {
                        faded(b, a, &|b| {
                            self.drawer_text(
                                tile.setting.label(),
                                label,
                                12.5 * s,
                                true,
                                Align::Leading,
                                b,
                                false,
                            )
                        })?;
                    }
                    for (b, a) in [(&muted, 1. - lit), (&on_accent, lit * 0.75)] {
                        faded(b, a, &|b| {
                            self.drawer_text(
                                &caption,
                                state,
                                11.5 * s,
                                false,
                                Align::Leading,
                                b,
                                false,
                            )
                        })?;
                    }
                    if opens {
                        faded(&muted, 1. - lit, &|b| {
                            self.drawer_text(
                                &chevron,
                                [r[2] - 30. * s, r[1] + 9. * s, r[2] - 8. * s, r[1] + 33. * s],
                                11. * s,
                                false,
                                Align::Center,
                                b,
                                true,
                            )
                        })?;
                    }
                }
                Ok(())
            };
            // A heading with a muted note after it and an optional trailing hint.
            let heading = |h: [f32; 4], title: &str, note: &str, hint: &str| -> Result<()> {
                let title_w = (title.chars().count() as f32 * 7.6 + 8.) * s;
                self.drawer_text(
                    title,
                    [h[0], h[1], h[0] + title_w, h[3]],
                    13. * s,
                    true,
                    Align::Leading,
                    &ink,
                    false,
                )?;
                let split = if hint.is_empty() {
                    h[2]
                } else {
                    h[2] - 130. * s
                };
                self.drawer_text(
                    note,
                    [h[0] + title_w, h[1], split, h[3]],
                    11.5 * s,
                    false,
                    Align::Leading,
                    &muted,
                    false,
                )?;
                if !hint.is_empty() {
                    self.drawer_text(
                        hint,
                        [split, h[1], h[2], h[3]],
                        11.5 * s,
                        false,
                        Align::Trailing,
                        &muted,
                        false,
                    )?;
                }
                Ok(())
            };
            let well = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.,
                    g: 0.,
                    b: 0.,
                    a: 0.22,
                },
                None,
            )?;
            // AWL_132: an in-panel page replaces the tiles.
            let page_result = view.page.as_ref().map(|page| {
                self.draw_panel_page(
                    page,
                    s,
                    &PageInk {
                        ink: &ink,
                        soft: &soft,
                        muted: &muted,
                        surface: &surface,
                        raised: &raised,
                        accent: &accent,
                        on_accent: &on_accent,
                        edge: &edge,
                    },
                )
            });
            if let Some(r) = page_result {
                r?;
            } else {
                self.d2d
                    .PushAxisAlignedClip(&rounded(vp, 0.).rect, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                let result = (|| -> Result<()> {
                    heading(
                        view.header,
                        "Tray",
                        "Shown in the sidebar",
                        if view.dragging {
                            "Drop on a tile to swap"
                        } else {
                            "Drag tiles to swap"
                        },
                    )?;
                    heading(
                        view.controls_header,
                        "Controls",
                        "\u{203A} opens Windows Settings",
                        "",
                    )?;
                    heading(view.settings_header, "Settings", "", "")?;
                    self.d2d
                        .FillRoundedRectangle(&rounded(view.links_box, 14. * s), &well);
                    for link in &view.links {
                        let r = link.rect;
                        self.glass(r, 10. * s, link.hover, s)?;
                        let all = link.setting == Setting::AllSettings;
                        self.setting_glyph(
                            link.setting,
                            [r[0] + 8. * s, r[1], r[0] + 32. * s, r[3]],
                            15. * s,
                            if all { &accent } else { &soft },
                        )?;
                        self.drawer_text(
                            link.setting.label(),
                            [r[0] + 42. * s, r[1], r[2] - 30. * s, r[3]],
                            13. * s,
                            all,
                            Align::Leading,
                            if all { &accent } else { &ink },
                            false,
                        )?;
                        self.drawer_text(
                            &chevron,
                            [r[2] - 28. * s, r[1], r[2] - 8. * s, r[3]],
                            11. * s,
                            false,
                            Align::Center,
                            &muted,
                            true,
                        )?;
                    }
                    for tile in view.slots.iter().filter(|t| !t.dragging) {
                        draw_tile(tile, true)?;
                    }
                    for tile in view.quick.iter().filter(|t| !t.dragging) {
                        draw_tile(tile, false)?;
                    }
                    // The dragged tile rides on top of everything else.
                    if let Some(t) = view.slots.iter().find(|t| t.dragging) {
                        draw_tile(t, true)?;
                    }
                    if let Some(t) = view.quick.iter().find(|t| t.dragging) {
                        draw_tile(t, false)?;
                    }
                    Ok(())
                })();
                self.d2d.PopAxisAlignedClip();
                result?;
                if let Some([a, b]) = view.scroll_thumb {
                    let h = vp[3] - vp[1];
                    let x = vp[2] + 5. * s;
                    let thumb = [x, vp[1] + a * h, x + 3. * s, vp[1] + b * h];
                    self.d2d
                        .FillRoundedRectangle(&rounded(thumb, 1.5 * s), &brush(0.92, 0.25)?);
                }
            }
            let f = view.footer;
            self.d2d.FillRectangle(
                &D2D_RECT_F {
                    left: f[0],
                    top: f[1],
                    right: f[2],
                    bottom: f[1] + s.max(1.),
                },
                &edge,
            );
            // Icon-only gear, bottom right: Windows Settings home.
            let a = view.all_settings;
            self.d2d
                .FillRoundedRectangle(&rounded(a, 10. * s), &surface);
            self.glass(a, 10. * s, view.all_settings_hover, s)?;
            self.setting_glyph(Setting::AllSettings, a, 16. * s, &soft)?;
        }
        Ok(())
    }
}

/// Brushes for an in-panel page.
pub(super) struct PageInk<'a> {
    pub ink: &'a ID2D1SolidColorBrush,
    pub soft: &'a ID2D1SolidColorBrush,
    pub muted: &'a ID2D1SolidColorBrush,
    pub surface: &'a ID2D1SolidColorBrush,
    pub raised: &'a ID2D1SolidColorBrush,
    pub accent: &'a ID2D1SolidColorBrush,
    pub on_accent: &'a ID2D1SolidColorBrush,
    pub edge: &'a ID2D1SolidColorBrush,
}
const BACK: u16 = 0xE76B;
const WIFI_BARS: [u16; 4] = [0xE872, 0xE873, 0xE874, 0xE701];
const LOCK: u16 = 0xE72E;
const EYE: u16 = 0xE890;
const EYE_OFF: u16 = 0xED1A;
const MONITOR: u16 = 0xE7F4;
fn glyph_text(g: u16) -> String {
    String::from_utf16_lossy(&[g])
}

impl Renderer {
    /// One in-panel page (AWL_132.md): header, Wi-Fi switch, rows, fields,
    /// buttons and notes, all at the rects the core layout gave.
    pub(super) fn draw_panel_page(&self, page: &PageView, s: f32, k: &PageInk) -> Result<()> {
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
            let alarm = self.solid(0.95, 0.47, 0.38, 1.)?;
            // Header: back button and title.
            let b = page.back;
            self.glass(b, 9. * s, if page.back_hover { 1. } else { 0. }, s)?;
            self.drawer_text(
                &glyph_text(BACK),
                b,
                13. * s,
                false,
                Align::Center,
                k.soft,
                true,
            )?;
            let h = page.header;
            self.drawer_text(
                page.title,
                [b[2] + 6. * s, h[1], h[2], h[3]],
                15. * s,
                true,
                Align::Leading,
                k.ink,
                false,
            )?;
            let button = |v: &ButtonView| -> Result<()> {
                let r = v.rect;
                let pill = rounded(r, (r[3] - r[1]) / 2.);
                let fill = if v.primary { k.accent } else { k.raised };
                let text = if v.primary { k.on_accent } else { k.ink };
                let a = if v.enabled { 1. } else { 0.4 };
                fill.SetOpacity(a);
                self.d2d.FillRoundedRectangle(&pill, fill);
                fill.SetOpacity(1.);
                if v.hover && v.enabled {
                    self.glass(r, (r[3] - r[1]) / 2., 1., s)?;
                }
                text.SetOpacity(a);
                let res = self.drawer_text(v.label, r, 12.5 * s, true, Align::Center, text, false);
                text.SetOpacity(1.);
                res
            };
            let body = page.body;
            self.d2d
                .PushAxisAlignedClip(&rounded(body, 0.).rect, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            let result = (|| -> Result<()> {
                if let Some((r, on, caption, hover)) = &page.switch {
                    let r = *r;
                    self.d2d
                        .FillRoundedRectangle(&rounded(r, 14. * s), k.surface);
                    self.glass(r, 14. * s, if *hover { 1. } else { 0. }, s)?;
                    self.drawer_text(
                        "Wi-Fi",
                        [
                            r[0] + 16. * s,
                            r[1] + 8. * s,
                            r[2] - 70. * s,
                            r[1] + 28. * s,
                        ],
                        13. * s,
                        true,
                        Align::Leading,
                        k.ink,
                        false,
                    )?;
                    self.drawer_text(
                        caption,
                        [
                            r[0] + 16. * s,
                            r[1] + 27. * s,
                            r[2] - 70. * s,
                            r[1] + 44. * s,
                        ],
                        11.5 * s,
                        false,
                        Align::Leading,
                        k.muted,
                        false,
                    )?;
                    // The switch: a pill with its knob left (off) or right (on).
                    let cy = (r[1] + r[3]) / 2.;
                    let sw = [r[2] - 58. * s, cy - 10. * s, r[2] - 16. * s, cy + 10. * s];
                    let pill = rounded(sw, 10. * s);
                    if *on {
                        self.d2d.FillRoundedRectangle(&pill, k.accent);
                    } else {
                        self.d2d.DrawRoundedRectangle(&pill, k.soft, 1.5 * s, None);
                    }
                    let kx = if *on {
                        sw[2] - 10. * s
                    } else {
                        sw[0] + 10. * s
                    };
                    self.d2d.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: kx, Y: cy },
                            radiusX: 6. * s,
                            radiusY: 6. * s,
                        },
                        if *on { k.on_accent } else { k.soft },
                    );
                }
                if let Some((r, text)) = page.message {
                    self.drawer_text(text, r, 13. * s, false, Align::Center, k.muted, false)?;
                }
                if let Some(v) = &page.state_button {
                    button(v)?;
                }
                for row in &page.rows {
                    let r = row.rect;
                    let a = if row.enabled { 1. } else { 0.45 };
                    if row.selected {
                        self.d2d
                            .FillRoundedRectangle(&rounded(r, 12. * s), k.surface);
                    }
                    if row.lit && row.bars == 0 {
                        // The current display mode.
                        self.d2d
                            .FillRoundedRectangle(&rounded(r, 12. * s), k.surface);
                        self.d2d.DrawRoundedRectangle(
                            &rounded(r, 12. * s),
                            k.accent,
                            1.5 * s,
                            None,
                        );
                    }
                    self.glass(row.head, 12. * s, if row.hover { 1. } else { 0. }, s)?;
                    let hd = row.head;
                    let icon = [hd[0] + 8. * s, hd[1], hd[0] + 40. * s, hd[3]];
                    let glyph = if row.bars == 0 {
                        MONITOR
                    } else {
                        WIFI_BARS[usize::from(row.bars.clamp(1, 4)) - 1]
                    };
                    let tone = if row.lit { k.accent } else { k.soft };
                    tone.SetOpacity(a);
                    self.drawer_text(
                        &glyph_text(glyph),
                        icon,
                        16. * s,
                        false,
                        Align::Center,
                        tone,
                        true,
                    )?;
                    tone.SetOpacity(1.);
                    if row.secured {
                        self.drawer_text(
                            &glyph_text(LOCK),
                            [icon[2] - 14. * s, hd[1] + 26. * s, icon[2], hd[1] + 40. * s],
                            8. * s,
                            false,
                            Align::Center,
                            k.soft,
                            true,
                        )?;
                    }
                    let has_detail = !row.detail.is_empty();
                    let name_box = if has_detail {
                        [
                            hd[0] + 48. * s,
                            hd[1] + 8. * s,
                            hd[2] - 12. * s,
                            hd[1] + 28. * s,
                        ]
                    } else {
                        [hd[0] + 48. * s, hd[1], hd[2] - 12. * s, hd[3]]
                    };
                    k.ink.SetOpacity(a);
                    self.drawer_text(
                        &row.name,
                        name_box,
                        13. * s,
                        true,
                        Align::Leading,
                        k.ink,
                        false,
                    )?;
                    k.ink.SetOpacity(1.);
                    if has_detail {
                        self.drawer_text(
                            row.detail,
                            [
                                hd[0] + 48. * s,
                                hd[1] + 27. * s,
                                hd[2] - 12. * s,
                                hd[1] + 44. * s,
                            ],
                            11.5 * s,
                            false,
                            Align::Leading,
                            if row.lit { k.accent } else { k.muted },
                            false,
                        )?;
                    }
                    if let Some(f) = &row.field {
                        let fr = f.rect;
                        self.d2d
                            .FillRoundedRectangle(&rounded(fr, 9. * s), k.raised);
                        self.d2d.DrawRoundedRectangle(
                            &rounded(fr, 9. * s),
                            if f.focused { k.accent } else { k.edge },
                            if f.focused { 1.5 * s } else { s },
                            None,
                        );
                        let text_box = [fr[0] + 12. * s, fr[1], f.eye[0] - 4. * s, fr[3]];
                        if f.text.is_empty() {
                            self.drawer_text(
                                "Password",
                                text_box,
                                12.5 * s,
                                false,
                                Align::Leading,
                                k.muted,
                                false,
                            )?;
                        }
                        // AWL_148: the caret where it is, the selection lit.
                        if !f.text.is_empty() || f.mark.is_some() {
                            self.edit_line(
                                &f.text,
                                f.mark,
                                text_box,
                                12.5 * s,
                                false,
                                super::text_edit::EditAlign::Leading,
                                k.ink,
                                s,
                            )?;
                        }
                        self.drawer_text(
                            &glyph_text(if f.shown { EYE_OFF } else { EYE }),
                            f.eye,
                            14. * s,
                            false,
                            Align::Center,
                            k.soft,
                            true,
                        )?;
                    }
                    for v in &row.buttons {
                        button(v)?;
                    }
                    if let Some((r, text)) = row.error {
                        self.drawer_text(text, r, 11.5 * s, false, Align::Leading, &alarm, false)?;
                    }
                }
                if let Some((r, text)) = page.note {
                    self.drawer_text(text, r, 11.5 * s, false, Align::Leading, k.muted, false)?;
                }
                Ok(())
            })();
            self.d2d.PopAxisAlignedClip();
            result?;
            if let Some([a, b]) = page.scroll_thumb {
                let h = body[3] - body[1];
                let x = body[2] + 5. * s;
                let thumb = [x, body[1] + a * h, x + 3. * s, body[1] + b * h];
                self.d2d
                    .FillRoundedRectangle(&rounded(thumb, 1.5 * s), k.soft);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_setting_has_a_private_use_glyph() {
        for &s in Setting::ALL {
            assert!((0xE700..=0xF8FF).contains(&glyph(s)), "{s:?}");
        }
    }
}
