//! AWL_157: the Terminal tab: the output in monospace, the ? button and
//! the prompt line with its caret.
use super::*;
use super::system_drawer::Align;
use awl_core::terminal::{Kind, View};

impl Renderer {
    /// One line of monospace text clipped to `r`.
    unsafe fn mono(&self, text: &str, r: [f32; 4], size: f32, bold: bool, brush: &ID2D1SolidColorBrush) -> Result<()> {
        unsafe {
            let format = self.text_factory.CreateTextFormat(
                w!("Consolas"),
                None,
                if bold { DWRITE_FONT_WEIGHT_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL },
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-US"),
            )?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            let wide: Vec<u16> = text.encode_utf16().collect();
            self.d2d.DrawText(
                &wide,
                &format,
                &D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] },
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            Ok(())
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn paint_terminal(
        &self,
        v: &View,
        s: f32,
        ink: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
        card: &ID2D1SolidColorBrush,
        raised: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        unsafe {
            let rounded = |r: [f32; 4], radius: f32| D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] },
                radiusX: radius,
                radiusY: radius,
            };
            let color = |r: f32, g: f32, b: f32| {
                self.d2d.CreateSolidColorBrush(&D2D1_COLOR_F { r, g, b, a: 1. }, None)
            };
            let green = color(0.56, 0.86, 0.60)?;
            let red = color(1.0, 0.50, 0.47)?;
            let blue = color(0.55, 0.78, 1.0)?;
            self.d2d.FillRoundedRectangle(&rounded(v.card, 16. * s), card);
            // The ? button.
            let h = v.help;
            self.d2d.FillRoundedRectangle(
                &rounded(h, (h[3] - h[1]) / 2.),
                if v.help_hover { raised } else { card },
            );
            self.drawer_text("?", h, 15. * s, true, Align::Center, if v.help_hover { ink } else { muted }, false)?;
            let right = h[0] - 8. * s;
            for (y, kind, text) in &v.rows {
                let brush = match kind {
                    Kind::Input | Kind::Dim => muted,
                    Kind::Out => ink,
                    Kind::Ok => &green,
                    Kind::Err => &red,
                    Kind::Head => &blue,
                };
                self.mono(text, [v.left, *y, right.max(v.card[2] - 16. * s), *y + v.line_h], v.font, *kind == Kind::Head, brush)?;
            }
            if v.below > 0 {
                let p = v.prompt_box;
                self.mono(
                    &format!("↓ {} more", v.below),
                    [p[2] - 120. * s, p[1] - v.line_h - 4. * s, p[2] - 10. * s, p[1] - 4. * s],
                    v.font * 0.9,
                    false,
                    muted,
                )?;
            }
            // The prompt line.
            let p = v.prompt_box;
            self.d2d.FillRoundedRectangle(&rounded(p, 10. * s), raised);
            let adv = v.font * awl_core::terminal::ADVANCE as f32;
            let prompt_w = (v.prompt.chars().count() as f32 + 1.) * adv;
            let x0 = p[0] + 12. * s;
            self.mono(&v.prompt, [x0, p[1], x0 + prompt_w + adv, p[3]], v.font, true, &green)?;
            let busy_w = if v.busy.is_some() { 190. * s } else { 0. };
            if let Some(b) = &v.busy {
                let label: String = b.chars().take(14).collect();
                self.drawer_text(
                    &format!("{label}… Ctrl+C stops"),
                    [p[2] - busy_w, p[1], p[2] - 12. * s, p[3]],
                    12. * s,
                    false,
                    Align::Trailing,
                    muted,
                    false,
                )?;
            }
            let ix = x0 + prompt_w;
            self.edit_line_in(
                w!("Consolas"),
                None,
                &v.input,
                Some(v.mark),
                [ix, p[1] + 4. * s, p[2] - 12. * s - busy_w, p[3] - 4. * s],
                v.font,
                false,
                super::text_edit::EditAlign::Leading,
                ink,
                s,
            )?;
            Ok(())
        }
    }
}
