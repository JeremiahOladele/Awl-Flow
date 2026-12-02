//! Right-edge system drawer drawing (RIGHT_SYSTEM_PANEL.md slice 2). Draws into
//! the existing right strip from a CPU-geometry `DrawerView`; no new surface.
use super::*;
use awl_core::system_panel::{DrawerView, FeedState, Item, Setting, Tab, Value};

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
            let format = self.text_factory.CreateTextFormat(
                if icon_font {
                    w!("Segoe Fluent Icons")
                } else {
                    w!("Segoe UI")
                },
                None,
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
            let accent_color = D2D1_COLOR_F {
                r: 0.53,
                g: 0.65,
                b: 0.69,
                a: 1.,
            };
            let accent = self.d2d.CreateSolidColorBrush(&accent_color, None)?;
            let on_accent = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.043,
                    g: 0.07,
                    b: 0.08,
                    a: 1.,
                },
                None,
            )?;
            let ink = brush(0.92, 1.)?;
            let soft = brush(0.92, 0.82)?;
            let muted = brush(0.92, 0.58)?;
            let surface = brush(0.92, 0.06)?;
            let raised = brush(0.92, 0.10)?;
            let hover = brush(0.92, 0.05)?;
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
            for (i, &r) in view.tabs.iter().enumerate() {
                let tab = if i == 0 {
                    Tab::Notifications
                } else {
                    Tab::Configuration
                };
                let active = view.tab == tab;
                if active {
                    self.d2d.FillRoundedRectangle(&rounded(r, 9. * s), &raised);
                } else if view.hovered == Some(Item::Tab(tab)) {
                    self.d2d.FillRoundedRectangle(&rounded(r, 9. * s), &hover);
                }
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
            let vp = view.viewport;
            if view.tab == Tab::Notifications {
                let cx = (vp[0] + vp[2]) / 2.;
                let cy = vp[1] + ((vp[3] - vp[1]) * 0.3).min(120. * s);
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
                        "Awl does not read Windows notifications.",
                    ),
                    FeedState::Loading => ("Loading notifications", ""),
                    FeedState::Empty => ("No notifications", ""),
                    FeedState::Denied => ("Notification access denied", "Windows refused access."),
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
            } else {
                self.d2d
                    .PushAxisAlignedClip(&rounded(vp, 0.).rect, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                let result = (|| -> Result<()> {
                    let h = view.header;
                    self.drawer_text(
                        "Tray",
                        [h[0], h[1], h[0] + 60. * s, h[3]],
                        13. * s,
                        true,
                        Align::Leading,
                        &ink,
                        false,
                    )?;
                    if view.editing {
                        let hint = if view.selected_slot.is_some() {
                            "Pick a tile, or another slot"
                        } else {
                            "Pick a slot to change"
                        };
                        self.drawer_text(
                            hint,
                            [h[0] + 44. * s, h[1], view.edit[0] - 6. * s, h[3]],
                            11.5 * s,
                            false,
                            Align::Leading,
                            &muted,
                            false,
                        )?;
                    }
                    if view.hovered == Some(Item::Edit) {
                        self.d2d
                            .FillRoundedRectangle(&rounded(view.edit, 8. * s), &hover);
                    }
                    self.drawer_text(
                        if view.editing { "Done" } else { "Edit" },
                        [
                            view.edit[0],
                            view.edit[1],
                            view.edit[2] - 6. * s,
                            view.edit[3],
                        ],
                        12. * s,
                        true,
                        Align::Trailing,
                        &accent,
                        false,
                    )?;
                    for (i, tile) in view.slots.iter().enumerate() {
                        let r = tile.rect;
                        let selected = view.selected_slot == Some(i);
                        self.d2d
                            .FillRoundedRectangle(&rounded(r, 16. * s), &surface);
                        if view.hovered == Some(Item::Slot(i)) {
                            self.d2d.FillRoundedRectangle(&rounded(r, 16. * s), &hover);
                        }
                        if selected {
                            self.d2d.DrawRoundedRectangle(
                                &rounded(r, 16. * s),
                                &accent,
                                2. * s,
                                None,
                            );
                        } else if view.editing {
                            self.d2d.DrawRoundedRectangle(
                                &rounded(r, 16. * s),
                                &muted,
                                1. * s,
                                None,
                            );
                        }
                        let cx = (r[0] + r[2]) / 2.;
                        let top = r[1] + 14. * s;
                        let lit = tile.value.lit();
                        self.d2d.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: Vector2 {
                                    X: cx,
                                    Y: top + 20. * s,
                                },
                                radiusX: 20. * s,
                                radiusY: 20. * s,
                            },
                            if lit { &accent } else { &raised },
                        );
                        self.setting_glyph(
                            tile.setting,
                            [cx - 20. * s, top, cx + 20. * s, top + 40. * s],
                            16. * s,
                            if lit { &on_accent } else { &ink },
                        )?;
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
                    }
                    for tile in &view.quick {
                        let r = tile.rect;
                        let pill = [r[0], r[1], r[2], r[1] + 52. * s];
                        let lit = tile.value.lit() && !view.editing;
                        self.d2d.FillRoundedRectangle(
                            &rounded(pill, 14. * s),
                            if lit { &accent } else { &surface },
                        );
                        if view.hovered == Some(Item::Quick(tile.setting)) {
                            self.d2d
                                .FillRoundedRectangle(&rounded(pill, 14. * s), &hover);
                        }
                        if view.editing {
                            self.d2d.DrawRoundedRectangle(
                                &rounded(pill, 14. * s),
                                if view.selected_slot.is_some() {
                                    &accent
                                } else {
                                    &muted
                                },
                                1.2 * s,
                                None,
                            );
                        }
                        self.setting_glyph(
                            tile.setting,
                            pill,
                            16. * s,
                            if lit { &on_accent } else { &soft },
                        )?;
                        self.drawer_text(
                            tile.setting.label(),
                            [r[0], pill[3] + 5. * s, r[2], r[3]],
                            12. * s,
                            false,
                            Align::Center,
                            &soft,
                            false,
                        )?;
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
                let a = view.all_settings;
                if view.hovered == Some(Item::AllSettings) {
                    self.d2d.FillRoundedRectangle(&rounded(a, 10. * s), &hover);
                }
                self.setting_glyph(
                    Setting::AllSettings,
                    [a[0] + 8. * s, a[1], a[0] + 30. * s, a[3]],
                    14. * s,
                    &soft,
                )?;
                self.drawer_text(
                    "All settings",
                    [a[0] + 34. * s, a[1], a[2] - 8. * s, a[3]],
                    12.5 * s,
                    false,
                    Align::Leading,
                    &soft,
                    false,
                )?;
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
