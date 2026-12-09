//! AWL_149: the Extensions view in Search: two tabs, rows with a type and
//! version, Enable/Disable or Install, and Delete (which asks once more).
use super::system_drawer::Align;
use super::*;
use awl_core::extensions::{ExtView, Hit, Tab};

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
                let x = r[0] + 16. * s;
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
