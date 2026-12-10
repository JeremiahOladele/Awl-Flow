//! AWL_148: one line of editable text: the selection highlight, the text,
//! and a steady caret where it is (no blink timer, so no idle redraws).
//! Long text scrolls so the caret stays in view.
use super::*;
use awl_core::text_edit::Mark;

/// How the line sits in its box.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditAlign {
    Leading,
    /// Centred while it fits (the picker's name under a card).
    Center,
}

fn utf16_at(text: &str, chars: usize) -> u32 {
    text.chars().take(chars).map(char::len_utf16).sum::<usize>() as u32
}

impl Renderer {
    /// Draw `text` in `clip` (pixels) at `size` (pixels). With a mark, the
    /// selection is highlighted and the caret drawn. Returns the right
    /// edge of the drawn text (for a note after it).
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn edit_line(
        &self,
        text: &str,
        mark: Option<Mark>,
        clip: [f32; 4],
        size: f32,
        semibold: bool,
        align: EditAlign,
        ink: &ID2D1SolidColorBrush,
        s: f32,
    ) -> Result<f32> {
        unsafe { self.edit_line_in(self.fonts.ui(), self.fonts.ui_set(), text, mark, clip, size, semibold, align, ink, s) }
    }
    /// AWL_157: `edit_line` in another font (the Terminal's monospace).
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn edit_line_in(
        &self,
        family: PCWSTR,
        set: Option<&IDWriteFontCollection>,
        text: &str,
        mark: Option<Mark>,
        clip: [f32; 4],
        size: f32,
        semibold: bool,
        align: EditAlign,
        ink: &ID2D1SolidColorBrush,
        s: f32,
    ) -> Result<f32> {
        unsafe {
            let format = self.text_factory.CreateTextFormat(
                family,
                set,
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
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            let wide: Vec<u16> = text.encode_utf16().collect();
            let height = (clip[3] - clip[1]).max(1.);
            let layout = self
                .text_factory
                .CreateTextLayout(&wide, &format, 32768. * s.max(1.), height)?;
            let mut metrics = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut metrics)?;
            let width = metrics.widthIncludingTrailingWhitespace;
            let room = (clip[2] - clip[0]).max(1.);
            let x_at = |chars: usize| -> Result<f32> {
                let (mut x, mut y) = (0f32, 0f32);
                let mut hit = DWRITE_HIT_TEST_METRICS::default();
                layout.HitTestTextPosition(utf16_at(text, chars), false, &mut x, &mut y, &mut hit)?;
                Ok(x)
            };
            let caret_x = match mark {
                Some(m) => x_at(m.caret)?,
                None => width,
            };
            // Fits: no scrolling. Otherwise the caret stays in view (the
            // end shows while typing at the end).
            let left = if width + 2. * s <= room {
                match align {
                    EditAlign::Leading => clip[0],
                    EditAlign::Center => clip[0] + (room - width) / 2.,
                }
            } else {
                clip[0] - (caret_x - room + 3. * s).max(0.)
            };
            self.d2d.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: clip[0],
                    top: clip[1],
                    right: clip[2],
                    bottom: clip[3],
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            let cy = (clip[1] + clip[3]) / 2.;
            let half = (size * 0.68).min(height / 2.);
            let result = (|| -> Result<f32> {
                if let Some((a, b)) = mark.and_then(|m| m.selection) {
                    let selection = self.d2d.CreateSolidColorBrush(
                        &D2D1_COLOR_F {
                            r: 0.35,
                            g: 0.6,
                            b: 1.,
                            a: 0.45,
                        },
                        None,
                    )?;
                    self.d2d.FillRectangle(
                        &D2D_RECT_F {
                            left: left + x_at(a)?,
                            top: cy - half,
                            right: left + x_at(b)?,
                            bottom: cy + half,
                        },
                        &selection,
                    );
                }
                self.d2d.DrawTextLayout(
                    Vector2 { X: left, Y: clip[1] },
                    &layout,
                    ink,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                );
                if mark.is_some() {
                    let x = (left + caret_x).clamp(clip[0], clip[2] - 1. * s);
                    self.d2d.FillRectangle(
                        &D2D_RECT_F {
                            left: x,
                            top: cy - half,
                            right: x + 1.2 * s,
                            bottom: cy + half,
                        },
                        ink,
                    );
                }
                Ok((left + width).min(clip[2]))
            })();
            self.d2d.PopAxisAlignedClip();
            result
        }
    }
}
