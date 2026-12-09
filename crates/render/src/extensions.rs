//! AWL_149: the Extensions view in Search: two tabs, rows with a type and
//! version, Enable/Disable or Install, and Delete (which asks once more).
use super::system_drawer::Align;
use super::*;
use awl_core::extensions::{ExtView, Hit, PanelHit, PanelView, Sprite, Tab};

impl Renderer {
    pub(super) unsafe fn draw_extensions(
        &self,
        view: &ExtView,
        s: f32,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        let rounded = |r: [f32; 4], radius: f32| D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] },
            radiusX: radius * s,
            radiusY: radius * s,
        };
        let lit_hit = |h: Hit| view.hovered == Some(h) || view.pressed == Some(h);
        unsafe {
            let plain = self.d2d.CreateSolidColorBrush(&self.ui_color(0.94, 0.06), None)?;
            let raised = self.d2d.CreateSolidColorBrush(&self.ui_color(0.94, 0.12), None)?;
            let accent = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F { r: 0.55, g: 0.78, b: 1., a: 1. },
                None,
            )?;
            let alarm = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F { r: 1., g: 0.55, b: 0.5, a: 1. },
                None,
            )?;
            for (n, (tab, label)) in [(Tab::Installed, "Installed"), (Tab::Browse, "Browse")]
                .into_iter()
                .enumerate()
            {
                let r = view.tabs[n];
                let on = view.tab == tab;
                let radius = (r[3] - r[1]) / 2. / s;
                self.d2d.FillRoundedRectangle(&rounded(r, radius), if on { &raised } else { &plain });
                if on || lit_hit(Hit::Tab(tab)) {
                    self.glass(r, radius * s, 1., s)?;
                }
                self.drawer_text(label, r, 13. * s, on, Align::Center, if on { white } else { muted }, false)?;
            }
            for (n, row) in view.rows.iter().enumerate() {
                let r = row.rect;
                self.d2d.FillRoundedRectangle(&rounded(r, 12.), &plain);
                if row.lit {
                    self.d2d.DrawRoundedRectangle(&rounded(r, 12.), &accent, 1.2 * s, None);
                }
                let right = row
                    .delete
                    .or(row.primary.map(|p| p.0))
                    .map_or(r[2] - 12. * s, |b| b[0] - 12. * s);
                // AWL_150: the extension's icon, or its type's glyph.
                self.ext_icon(row.icon.as_ref(), row.glyph, row.icon_rect, s, &raised, white)?;
                let x = row.icon_rect[2] + 12. * s;
                let name_w = (right - x) * 0.6;
                self.drawer_text(&row.name, [x, r[1] + 8. * s, x + name_w, r[1] + 30. * s], 14. * s, true, Align::Leading, white, false)?;
                self.drawer_text(&row.detail, [x + name_w + 8. * s, r[1] + 8. * s, right, r[1] + 30. * s], 11.5 * s, false, Align::Trailing, muted, false)?;
                self.drawer_text(&row.description, [x, r[1] + 32. * s, right, r[3] - 8. * s], 12. * s, false, Align::Leading, muted, false)?;
                if let Some((b, label, usable)) = row.primary {
                    let radius = (b[3] - b[1]) / 2. / s;
                    let primary = usable && (label == "Enable" || label == "Install");
                    self.d2d.FillRoundedRectangle(&rounded(b, radius), if primary { &raised } else { &plain });
                    if usable && lit_hit(Hit::Primary(n)) {
                        self.glass(b, radius * s, 1., s)?;
                    }
                    self.drawer_text(label, b, 12.5 * s, primary, Align::Center, if usable { white } else { muted }, false)?;
                }
                if let Some(b) = row.delete {
                    let radius = (b[3] - b[1]) / 2. / s;
                    self.d2d.FillRoundedRectangle(&rounded(b, radius), &plain);
                    if lit_hit(Hit::Delete(n)) {
                        self.glass(b, radius * s, 1., s)?;
                    }
                    let (label, ink) = if row.confirm { ("Delete?", &alarm) } else { ("Delete", muted) };
                    self.drawer_text(label, b, 12.5 * s, row.confirm, Align::Center, ink, false)?;
                }
            }
            let t = view.tabs[1];
            let mut status = Vec::new();
            if view.above > 0 {
                status.push(format!("{} above", view.above));
            }
            if view.below > 0 {
                status.push(format!("{} more below", view.below));
            }
            if let Some(note) = &view.note {
                status.insert(0, note.clone());
            }
            if !status.is_empty() {
                let left = t[2] + 16. * s;
                let right = view.rows.first().map_or(left + 400. * s, |r| r.rect[2]);
                self.drawer_text(&status.join(" · "), [left, t[1], right, t[3]], 12. * s, false, Align::Trailing, muted, false)?;
            }
        }
        Ok(())
    }
}

impl Renderer {
    /// AWL_150: a picture fitted and centred in `r` (pixels).
    pub(super) unsafe fn sprite(&self, sp: &Sprite, r: [f32; 4]) -> Result<()> {
        unsafe { self.icon_image(&(sp.pixels.clone(), sp.w, sp.h), r, 1e6, true) }
    }
    /// AWL_150: an extension's icon on a soft plate, or its type's glyph.
    pub(super) unsafe fn ext_icon(
        &self,
        icon: Option<&Sprite>,
        glyph: u16,
        r: [f32; 4],
        s: f32,
        plate: &ID2D1SolidColorBrush,
        ink: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] },
                radiusX: 9. * s,
                radiusY: 9. * s,
            };
            match icon {
                Some(sp) => self.sprite(sp, r)?,
                None => {
                    self.d2d.FillRoundedRectangle(&rr, plate);
                    let g = String::from_utf16_lossy(&[glyph]);
                    self.drawer_text(&g, r, (r[3] - r[1]) * 0.45, false, Align::Center, ink, true)?;
                }
            }
            Ok(())
        }
    }
    /// AWL_150: an on/off switch in `r`.
    unsafe fn switch(&self, r: [f32; 4], on: bool, lit: bool, track: &ID2D1SolidColorBrush, accent: &ID2D1SolidColorBrush, knob: &ID2D1SolidColorBrush) {
        let h = r[3] - r[1];
        let rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] },
            radiusX: h / 2.,
            radiusY: h / 2.,
        };
        unsafe {
            self.d2d.FillRoundedRectangle(&rr, if on { accent } else { track });
            if lit {
                self.d2d.FillRoundedRectangle(&rr, track);
            }
            let k = h * 0.36;
            let cx = if on { r[2] - h / 2. } else { r[0] + h / 2. };
            self.d2d.FillEllipse(
                &D2D1_ELLIPSE { point: Vector2 { X: cx, Y: (r[1] + r[3]) / 2. }, radiusX: k, radiusY: k },
                knob,
            );
        }
    }
    /// AWL_150: the top panel's Extensions tab.
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn paint_ext_panel(
        &self,
        v: &PanelView,
        s: f32,
        ink: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
        card: &ID2D1SolidColorBrush,
        raised: &ID2D1SolidColorBrush,
        accent: &ID2D1SolidColorBrush,
        dark: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        let rounded = |r: [f32; 4], radius: f32| D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] },
            radiusX: radius * s,
            radiusY: radius * s,
        };
        let lit = |h: &PanelHit| v.hover.as_ref() == Some(h);
        let button = |r: [f32; 4], label: &str, h: &PanelHit, strong: bool, ink_b: &ID2D1SolidColorBrush| -> Result<()> {
            unsafe {
                let radius = (r[3] - r[1]) / 2. / s;
                self.d2d.FillRoundedRectangle(&rounded(r, radius), raised);
                if lit(h) {
                    self.d2d.FillRoundedRectangle(&rounded(r, radius), raised);
                }
                self.drawer_text(label, r, 12. * s, strong, Align::Center, ink_b, false)
            }
        };
        let alarm = self.solid(1., 0.55, 0.5, 1.)?;
        unsafe {
            if let Some(b) = v.back {
                // The arrow is an icon-font glyph.
                let radius = (b[3] - b[1]) / 2. / s;
                self.d2d.FillRoundedRectangle(&rounded(b, radius), raised);
                if lit(&PanelHit::Back) {
                    self.d2d.FillRoundedRectangle(&rounded(b, radius), raised);
                }
                let g = String::from_utf16_lossy(&[0xE72B]);
                self.drawer_text(&g, b, 12. * s, false, Align::Center, ink, true)?;
            }
            self.drawer_text(&v.title.1, v.title.0, 14. * s, true, Align::Leading, ink, false)?;
            let (ar, label, h) = (&v.action.0, &v.action.1, &v.action.2);
            button(*ar, label, h, true, ink)?;
            for row in &v.rows {
                let r = row.rect;
                self.d2d.FillRoundedRectangle(&rounded(r, 14.), card);
                self.ext_icon(row.icon.as_ref(), row.glyph, row.icon_rect, s, raised, ink)?;
                let x = row.icon_rect[2] + 12. * s;
                let right = row.switch.map_or(row.settings.map_or(row.delete[0], |b| b[0]), |b| b[0]) - 10. * s;
                let cy = (r[1] + r[3]) / 2.;
                self.drawer_text(&row.name, [x, r[1] + 7. * s, right, cy + 1. * s], 13.5 * s, true, Align::Leading, ink, false)?;
                self.drawer_text(&row.detail, [x, cy, right, r[3] - 6. * s], 11.5 * s, false, Align::Leading, muted, false)?;
                if let Some(sw) = row.switch {
                    self.switch(sw, row.on, lit(&PanelHit::Switch(row.id.clone())), raised, accent, if row.on { dark } else { ink });
                }
                if let Some(b) = row.settings {
                    button(b, "Settings", &PanelHit::Settings(row.id.clone()), false, ink)?;
                }
                let (label, ink_b) = if row.confirm { ("Delete?", &alarm) } else { ("Delete", muted) };
                button(row.delete, label, &PanelHit::Delete(row.id.clone()), row.confirm, ink_b)?;
            }
            for row in &v.settings {
                let r = row.rect;
                self.d2d.FillRoundedRectangle(&rounded(r, 14.), card);
                let label_right = row
                    .controls
                    .first()
                    .map_or(r[2], |c| c.0[0])
                    .min(row.value.as_ref().map_or(r[2], |v| v.0[0] - 40. * s));
                self.drawer_text(&row.label, [r[0] + 16. * s, r[1], label_right - 8. * s, r[3]], 13. * s, false, Align::Leading, ink, false)?;
                if let Some((vr, text)) = &row.value {
                    self.drawer_text(text, *vr, 13. * s, true, Align::Center, ink, false)?;
                }
                if let Some((sw, on)) = row.switch {
                    let h = &row.controls[0].2;
                    self.switch(sw, on, lit(h), raised, accent, if on { dark } else { ink });
                    continue;
                }
                for (cr, label, h, selected) in &row.controls {
                    let radius = (cr[3] - cr[1]) / 2. / s;
                    if *selected {
                        self.d2d.FillRoundedRectangle(&rounded(*cr, radius), accent);
                        self.drawer_text(label, *cr, 12. * s, true, Align::Center, dark, false)?;
                    } else {
                        button(*cr, label, h, false, ink)?;
                    }
                }
            }
            let mut status = Vec::new();
            if v.above > 0 {
                status.push(format!("{} above", v.above));
            }
            if v.below > 0 {
                status.push(format!("{} more below", v.below));
            }
            if !status.is_empty() {
                let t = v.title.0;
                self.drawer_text(&status.join(" · "), [t[0], t[1], v.action.0[0] - 12. * s, t[3]], 11.5 * s, false, Align::Trailing, muted, false)?;
            }
            if let Some((nr, text)) = &v.note {
                self.drawer_text(text, *nr, 12. * s, false, Align::Center, muted, false)?;
            }
        }
        Ok(())
    }
}
