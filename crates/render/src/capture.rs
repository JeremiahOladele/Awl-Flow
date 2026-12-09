//! Awl Capture drawing (AWL_CAPTURE_SCREENSHOTS.md, AWL_CAPTURE_ATTACHED.md).
//!
//! - The picking layer: one temporary full-monitor visual in the monitor's
//!   overlay, under the border's strips, present only while picking. It
//!   shows the frozen screen, dimmed, the region box or window outline, the
//!   hint and the open quality list.
//! - The capture section: the bar, the recording report and the review page
//!   are a section of the border (the shader paints its frost); this file
//!   draws their buttons, texts and preview into the strips' label surfaces
//!   from `awl_core::capture::View`, the same layout that takes the input.
use super::*;
use awl_core::capture::{
    Button, Capture, Mode, Phase, Target, View, meta_text, play_text, size_text,
};

pub struct CaptureLayer {
    chain: IDXGISwapChain1,
    visual: IDCompositionVisual,
    root: Option<IDCompositionVisual>,
    frozen: ID2D1Bitmap1,
    pub width: u32,
    pub height: u32,
}

fn rect(r: [f32; 4]) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r[0],
        top: r[1],
        right: r[2],
        bottom: r[3],
    }
}
fn rgba(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}
fn rounded(r: [f32; 4], radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: rect(r),
        radiusX: radius,
        radiusY: radius,
    }
}
fn ellipse(cx: f32, cy: f32, radius: f32) -> D2D1_ELLIPSE {
    D2D1_ELLIPSE {
        point: Vector2 { X: cx, Y: cy },
        radiusX: radius,
        radiusY: radius,
    }
}
/// Segoe Fluent Icons code points used by Awl Capture.
fn glyph(b: Button) -> u16 {
    match b {
        Button::Mode(Mode::Screenshot) => 0xE722,
        Button::Mode(Mode::Record) => 0xE714,
        Button::Target(Target::Full) => 0xE7F4,
        Button::Target(Target::Window) => 0xE8A7,
        Button::Target(Target::Region) => 0xE7A8,
        Button::Capture => 0xE722,
        Button::Record => 0xE7C8,
        Button::Quality => 0xE70D,
        Button::Mic => 0xE720,
        Button::QualityItem(_) => 0xE73E,
        Button::Close => 0xE711,
        Button::Copy => 0xE8C8,
        Button::SaveAs => 0xE792,
        Button::Compressor => {
            super::app_search::command_glyph(awl_core::app_search::Command::Compressor)
        }
        Button::Converter => {
            super::app_search::command_glyph(awl_core::app_search::Command::Converter)
        }
        Button::Done => 0xE8FB,
        Button::Play => 0xE768,
        Button::Pause => 0xE769,
        Button::Stop => 0xE71A,
        Button::Seek => 0,
    }
}
/// The microphone-off glyph.
const MIC_OFF: u16 = 0xEC54;

/// The brushes Awl Capture draws with.
struct Ink {
    white: ID2D1SolidColorBrush,
    muted: ID2D1SolidColorBrush,
    dark: ID2D1SolidColorBrush,
    plate: ID2D1SolidColorBrush,
    line: ID2D1SolidColorBrush,
}
/// How one button is drawn.
#[derive(Clone, Copy, Default)]
struct Look {
    selected: bool,
    primary: bool,
    outlined: bool,
    disabled: bool,
    label: bool,
}

impl Renderer {
    fn bitmap_from(&self, pixels: &[u8], width: u32, height: u32) -> Result<ID2D1Bitmap1> {
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.,
            dpiY: 96.,
            ..Default::default()
        };
        unsafe {
            self.d2d.CreateBitmap(
                D2D_SIZE_U { width, height },
                Some(pixels.as_ptr().cast()),
                width * 4,
                &props,
            )
        }
    }
    fn ink(&self) -> Result<Ink> {
        unsafe {
            let brush = |c: D2D1_COLOR_F| self.d2d.CreateSolidColorBrush(&c, None);
            Ok(Ink {
                white: brush(rgba(1., 1., 1., 1.))?,
                muted: brush(rgba(1., 1., 1., 0.68))?,
                dark: brush(rgba(0.07, 0.07, 0.075, 1.))?,
                plate: brush(rgba(1., 1., 1., 0.12))?,
                line: brush(rgba(1., 1., 1., 0.12))?,
            })
        }
    }

    // ---- The picking layer ----

    /// Create the layer under `scene`'s strips for a frozen `width`×`height`
    /// screen (opaque BGRA). Nothing shows until the first draw.
    pub fn open_capture_layer(
        &self,
        scene: &FrameScene,
        frozen: &[u8],
        width: u32,
        height: u32,
    ) -> Result<CaptureLayer> {
        let frozen = self.bitmap_from(frozen, width, height)?;
        unsafe {
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width,
                Height: height,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                ..Default::default()
            };
            let chain = self
                .dxgi_factory
                .CreateSwapChainForComposition(&self.d3d, &desc, None)?;
            let visual = self.composition.CreateVisual()?;
            visual.SetContent(&chain)?;
            let mut layer = CaptureLayer {
                chain,
                visual,
                root: None,
                frozen,
                width,
                height,
            };
            self.keep_capture_layer(scene, &mut layer)?;
            Ok(layer)
        }
    }
    /// Re-attach the layer, under the strips, when the scene's root was
    /// replaced (a strip size change rebuilds it); otherwise nothing.
    pub fn keep_capture_layer(&self, scene: &FrameScene, layer: &mut CaptureLayer) -> Result<()> {
        if layer.root.as_ref().map(|r| r.as_raw()) == Some(scene._root.as_raw()) {
            return Ok(());
        }
        unsafe {
            if let Some(old) = layer.root.take() {
                let _ = old.RemoveVisual(&layer.visual);
            }
            // Below every strip: the border and the bar draw over it.
            // (With no reference visual, insertAbove = TRUE means "above no
            // sibling": the bottom of the z-order.)
            scene._root.AddVisual(&layer.visual, true, None)?;
            self.composition.Commit()?;
        }
        layer.root = Some(scene._root.clone());
        Ok(())
    }
    /// Remove the layer; the desktop shows again.
    pub fn close_capture_layer(&self, layer: CaptureLayer) {
        unsafe {
            if let Some(root) = &layer.root {
                let _ = root.RemoveVisual(&layer.visual);
            }
            let _ = self.composition.Commit();
        }
    }
    /// Paint the layer for `capture` and present it.
    pub fn draw_capture_layer(&mut self, layer: &CaptureLayer, capture: &Capture) -> Result<()> {
        unsafe {
            let surface: IDXGISurface = layer.chain.GetBuffer(0)?;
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
            let target = self
                .d2d
                .CreateBitmapFromDxgiSurface(&surface, Some(&props))?;
            self.paint_layer(&target, &layer.frozen, capture)?;
            drop(target);
            drop(surface);
            layer
                .chain
                .Present1(1, DXGI_PRESENT(0), &DXGI_PRESENT_PARAMETERS::default())
                .ok()?;
        }
        self.presents += 1;
        Ok(())
    }
    /// Preview export: the picking layer painted into a CPU-readable bitmap,
    /// written as raw BGRA (the border is composited over it by the caller).
    pub fn export_capture_layer(
        &self,
        frozen: (&[u8], u32, u32),
        capture: &Capture,
        output: &std::path::Path,
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let (pixels, width, height) = frozen;
        let frozen = self.bitmap_from(pixels, width, height)?;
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
            let size = D2D_SIZE_U { width, height };
            let target = self.d2d.CreateBitmap(size, None, 0, &props)?;
            self.paint_layer(&target, &frozen, capture)?;
            let read = self.d2d.CreateBitmap(
                size,
                None,
                0,
                &D2D1_BITMAP_PROPERTIES1 {
                    bitmapOptions: D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..props
                },
            )?;
            read.CopyFromBitmap(None, &target, None)?;
            let mapped = read.Map(D2D1_MAP_OPTIONS_READ)?;
            let mut out = Vec::with_capacity((width * height * 4) as usize);
            for y in 0..height as usize {
                out.extend_from_slice(std::slice::from_raw_parts(
                    mapped.bits.add(y * mapped.pitch as usize),
                    width as usize * 4,
                ));
            }
            read.Unmap()?;
            std::fs::write(output, out)?;
        }
        Ok(())
    }
    fn capture_text(
        &self,
        value: &str,
        r: [f32; 4],
        size: f32,
        bold: bool,
        center: bool,
        brush: &ID2D1SolidColorBrush,
        font: PCWSTR,
    ) -> Result<()> {
        unsafe {
            // AWL_149: a pack's picture for this icon.
            if font.0 == self.fonts.icons().0 {
                if let Some(image) = self.fonts.image_for(value) {
                    return self.icon_image(image, r, size, center);
                }
            }
            let f = self.text_factory.CreateTextFormat(
                font,
                self.fonts.set_for(font),
                if bold {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                },
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-US"),
            )?;
            f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            f.SetTextAlignment(if center {
                DWRITE_TEXT_ALIGNMENT_CENTER
            } else {
                DWRITE_TEXT_ALIGNMENT_LEADING
            })?;
            let trimming = DWRITE_TRIMMING {
                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                delimiter: 0,
                delimiterCount: 0,
            };
            let sign = self.text_factory.CreateEllipsisTrimmingSign(&f)?;
            f.SetTrimming(&trimming, &sign)?;
            let value: Vec<u16> = value.encode_utf16().collect();
            self.d2d.DrawText(
                &value,
                &f,
                &rect(r),
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
    }
    fn icon_text(&self, icon: u16) -> String {
        String::from_utf16_lossy(&[icon])
    }
    /// One button: its plate, hover glass, glyph and (optional) label.
    #[allow(clippy::too_many_arguments)]
    fn capture_button(
        &self,
        ink: &Ink,
        r: [f32; 4],
        s: f32,
        hovered: bool,
        look: Look,
        text: &str,
        icon: u16,
    ) -> Result<()> {
        unsafe {
            let radius = 12. * s;
            if look.primary {
                let fill = self.d2d.CreateSolidColorBrush(
                    &rgba(1., 1., 1., if look.disabled { 0.4 } else { 1. }),
                    None,
                )?;
                self.d2d.FillRoundedRectangle(&rounded(r, radius), &fill);
            } else if look.selected {
                self.d2d
                    .FillRoundedRectangle(&rounded(r, radius), &ink.plate);
            } else if look.outlined {
                let line = self
                    .d2d
                    .CreateSolidColorBrush(&rgba(1., 1., 1., 0.22), None)?;
                self.d2d.DrawRoundedRectangle(
                    &rounded([r[0] + 0.5, r[1] + 0.5, r[2] - 0.5, r[3] - 0.5], radius),
                    &line,
                    s,
                    None,
                );
            }
            if hovered && !look.disabled && !look.primary {
                self.glass(r, radius, 1., s)?;
            }
            let brush = if look.primary {
                &ink.dark
            } else if look.selected || look.outlined || hovered {
                &ink.white
            } else {
                &ink.muted
            };
            if !look.label || text.is_empty() {
                if icon != 0 {
                    self.capture_text(
                        &self.icon_text(icon),
                        r,
                        16. * s,
                        false,
                        true,
                        brush,
                        self.fonts.icons(),
                    )?;
                }
            } else {
                let gx = r[0] + 13. * s;
                self.capture_text(
                    &self.icon_text(icon),
                    [gx, r[1], gx + 18. * s, r[3]],
                    15. * s,
                    false,
                    true,
                    brush,
                    self.fonts.icons(),
                )?;
                self.capture_text(
                    text,
                    [gx + 26. * s, r[1], r[2] - 8. * s, r[3]],
                    13. * s,
                    look.selected || look.primary,
                    false,
                    brush,
                    self.fonts.ui(),
                )?;
            }
        }
        Ok(())
    }
    fn paint_layer(&self, target: &ID2D1Bitmap1, frozen: &ID2D1Bitmap1, c: &Capture) -> Result<()> {
        let (w, h) = (c.size[0], c.size[1]);
        unsafe {
            self.d2d.SetTarget(target);
            self.d2d.BeginDraw();
            self.d2d.SetTransform(&Matrix3x2::identity());
            self.d2d.Clear(Some(&rgba(0., 0., 0., 1.)));
            self.d2d.DrawBitmap(
                frozen,
                Some(&rect([0., 0., w, h])),
                1.,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                None,
                None,
            );
            let result = self.paint_layer_ui(c);
            let end = self.d2d.EndDraw(None, None);
            self.d2d.SetTarget(None);
            result?;
            end?;
        }
        Ok(())
    }
    /// The dimming, selection, hint and quality list over the frozen screen.
    fn paint_layer_ui(&self, c: &Capture) -> Result<()> {
        if c.phase != Phase::Picking {
            return Ok(());
        }
        let s = c.scale;
        let (w, h) = (c.size[0], c.size[1]);
        let top = c.top * s;
        let ink = self.ink()?;
        let theme = self.effective_theme();
        unsafe {
            let brush = |color: D2D1_COLOR_F| self.d2d.CreateSolidColorBrush(&color, None);
            let panel = brush(rgba(
                theme.border[0],
                theme.border[1],
                theme.border[2],
                0.95,
            ))?;
            let dim = |a: f32, keep: Option<[f32; 4]>| -> Result<()> {
                let shade = brush(rgba(0., 0., 0., a))?;
                match keep {
                    None => self.d2d.FillRectangle(&rect([0., 0., w, h]), &shade),
                    Some(k) => {
                        for r in [
                            [0., 0., w, k[1]],
                            [0., k[3], w, h],
                            [0., k[1], k[0], k[3]],
                            [k[2], k[1], w, k[3]],
                        ] {
                            if r[2] > r[0] && r[3] > r[1] {
                                self.d2d.FillRectangle(&rect(r), &shade);
                            }
                        }
                    }
                }
                Ok(())
            };
            let selection = c.selection();
            match c.target {
                Target::Full => dim(0.12, None)?,
                _ => dim(0.5, selection)?,
            }
            if let Some(k) = selection {
                let line = 1.5 * s;
                let inset = [
                    k[0] + line / 2.,
                    k[1] + line / 2.,
                    k[2] - line / 2.,
                    k[3] - line / 2.,
                ];
                self.d2d.DrawRectangle(&rect(inset), &ink.white, line, None);
                if c.target == Target::Region {
                    let g = 5. * s;
                    for (x, y) in [(k[0], k[1]), (k[2], k[1]), (k[0], k[3]), (k[2], k[3])] {
                        self.d2d.FillRoundedRectangle(
                            &rounded([x - g, y - g, x + g, y + g], 3. * s),
                            &ink.white,
                        );
                    }
                    let label =
                        size_text((k[2] - k[0]).round() as u32, (k[3] - k[1]).round() as u32);
                    let lw = (16 + 8 * label.chars().count()) as f32 * s;
                    let ly = if k[1] - 34. * s >= top {
                        k[1] - 34. * s
                    } else {
                        k[1] + 8. * s
                    };
                    let lx = k[0].min(w - lw).max(0.);
                    let tag = [lx, ly, lx + lw, ly + 26. * s];
                    self.d2d.FillRoundedRectangle(&rounded(tag, 8. * s), &panel);
                    self.capture_text(&label, tag, 12. * s, true, true, &ink.white, self.fonts.ui())?;
                }
            }
            let bar = c.bar();
            let hovered = c.hovered_button();
            if let Some(m) = c.menu() {
                self.d2d
                    .FillRoundedRectangle(&rounded(m.bounds, 14. * s), &panel);
                for (b, r) in &m.items {
                    let Button::QualityItem(q) = b else { continue };
                    let chosen = *q == c.quality;
                    if chosen {
                        self.d2d
                            .FillRoundedRectangle(&rounded(*r, 9. * s), &ink.plate);
                    }
                    if hovered == Some(*b) {
                        self.glass(*r, 9. * s, 1., s)?;
                    }
                    let native =
                        c.qualities.last() == Some(q) && !awl_core::capture::QUALITIES.contains(q);
                    let text = if native {
                        format!("{q}p (screen)")
                    } else {
                        format!("{q}p")
                    };
                    self.capture_text(
                        &text,
                        [r[0] + 12. * s, r[1], r[2] - 28. * s, r[3]],
                        13. * s,
                        chosen,
                        false,
                        if chosen { &ink.white } else { &ink.muted },
                        self.fonts.ui(),
                    )?;
                    if chosen {
                        self.capture_text(
                            &self.icon_text(glyph(*b)),
                            [r[2] - 28. * s, r[1], r[2] - 8. * s, r[3]],
                            12. * s,
                            false,
                            true,
                            &ink.white,
                            self.fonts.icons(),
                        )?;
                    }
                }
            }
            if bar.hint[3] > top && !c.menu_open {
                let hint_text = match c.mode {
                    Mode::Screenshot => c.target.hint(),
                    Mode::Record => c.target.record_hint(),
                };
                let hw = ((14 + 7 * hint_text.chars().count()) as f32 * s)
                    .min(bar.hint[2] - bar.hint[0]);
                let cx = (bar.hint[0] + bar.hint[2]) / 2.;
                let pill = [cx - hw / 2., bar.hint[1], cx + hw / 2., bar.hint[3]];
                let back = brush(rgba(
                    theme.border[0],
                    theme.border[1],
                    theme.border[2],
                    0.85,
                ))?;
                self.d2d
                    .FillRoundedRectangle(&rounded(pill, 11. * s), &back);
                self.capture_text(hint_text, pill, 12. * s, false, true, &ink.muted, self.fonts.ui())?;
            }
        }
        Ok(())
    }

    // ---- The capture section (in the strips' label surfaces) ----

    /// The image the review page previews (a screenshot, or a recording's
    /// first frame); None removes it.
    pub fn set_capture_image(&mut self, image: Option<(&[u8], u32, u32)>) -> Result<()> {
        self.capture_image = match image {
            Some((pixels, w, h)) => {
                self.capture_serial += 1;
                Some((self.capture_serial, self.bitmap_from(pixels, w, h)?))
            }
            None => None,
        };
        Ok(())
    }
    /// The capture section's drawn area (pixels), for strip overlap.
    fn capture_area(v: &View) -> Option<[f32; 4]> {
        let shape = if let Some(b) = &v.bar {
            b.shape
        } else if let Some(r) = &v.review {
            r.shape
        } else {
            v.pill.as_ref()?.layout.bounds
        };
        Some([shape[0], v.clip_top, shape[2], shape[3]])
    }
    pub(super) fn capture_intersects(&self, band: Rect) -> bool {
        self.capture
            .as_ref()
            .and_then(Self::capture_area)
            .is_some_and(|a| {
                a[0] < band.right() as f32
                    && a[2] > band.x as f32
                    && a[1] < band.bottom() as f32
                    && a[3] > band.y as f32
            })
    }
    /// The view (and preview image) when it shows in `band` (part of a
    /// strip's repaint key).
    pub(super) fn capture_for_band(&self, band: Rect) -> Option<(View, u64)> {
        self.capture
            .as_ref()
            .filter(|_| self.capture_intersects(band))
            .map(|v| (v.clone(), self.capture_image.as_ref().map_or(0, |i| i.0)))
    }
    pub(super) fn draw_capture(&self, band: Rect) -> Result<()> {
        if !self.capture_intersects(band) {
            return Ok(());
        }
        let Some(v) = &self.capture else {
            return Ok(());
        };
        unsafe {
            self.d2d.PushAxisAlignedClip(
                &rect([-1e6, v.clip_top, 1e6, 1e6]),
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            let result = self.paint_section(v);
            self.d2d.PopAxisAlignedClip();
            result
        }
    }
    /// The bar's, review page's or report's contents; the frost behind them
    /// is the section itself.
    fn paint_section(&self, v: &View) -> Result<()> {
        let s = v.scale;
        let ink = self.ink()?;
        let hov = |b: Button| v.hovered == Some(b);
        unsafe {
            if let Some(bar) = &v.bar {
                for sep in &bar.separators {
                    self.d2d.FillRectangle(&rect(*sep), &ink.line);
                }
                let quality = format!("{}p", v.quality);
                for (b, r) in &bar.buttons {
                    let label = bar.labels;
                    match b {
                        Button::Mode(m) => self.capture_button(
                            &ink,
                            *r,
                            s,
                            hov(*b),
                            Look {
                                selected: *m == v.mode,
                                label,
                                ..Default::default()
                            },
                            b.label(),
                            glyph(*b),
                        )?,
                        Button::Target(t) => self.capture_button(
                            &ink,
                            *r,
                            s,
                            hov(*b),
                            Look {
                                selected: *t == v.target,
                                label,
                                ..Default::default()
                            },
                            b.label(),
                            glyph(*b),
                        )?,
                        Button::Capture | Button::Record => {
                            self.capture_button(
                                &ink,
                                *r,
                                s,
                                hov(*b),
                                Look {
                                    primary: true,
                                    disabled: !v.enabled,
                                    label: true,
                                    ..Default::default()
                                },
                                b.label(),
                                glyph(*b),
                            )?;
                            if *b == Button::Record {
                                // The record dot in red over the dark glyph.
                                let red = self.d2d.CreateSolidColorBrush(
                                    &rgba(0.86, 0.16, 0.16, if v.enabled { 1. } else { 0.5 }),
                                    None,
                                )?;
                                self.d2d.FillEllipse(
                                    &ellipse(r[0] + 22. * s, (r[1] + r[3]) / 2., 5. * s),
                                    &red,
                                );
                            }
                        }
                        Button::Quality => {
                            let open = v.menu_open;
                            self.capture_button(
                                &ink,
                                *r,
                                s,
                                hov(*b),
                                Look {
                                    selected: open,
                                    outlined: !open,
                                    ..Default::default()
                                },
                                "",
                                0,
                            )?;
                            let tw = if label {
                                r[2] - r[0] - 30. * s
                            } else {
                                r[2] - r[0]
                            };
                            self.capture_text(
                                &quality,
                                [r[0], r[1], r[0] + tw, r[3]],
                                13. * s,
                                true,
                                true,
                                &ink.white,
                                self.fonts.ui(),
                            )?;
                            if label {
                                self.capture_text(
                                    &self.icon_text(glyph(*b)),
                                    [r[2] - 30. * s, r[1], r[2] - 8. * s, r[3]],
                                    10. * s,
                                    false,
                                    true,
                                    &ink.white,
                                    self.fonts.icons(),
                                )?;
                            }
                        }
                        Button::Mic => {
                            let (text, icon) = if v.mic {
                                ("Mic on", glyph(*b))
                            } else {
                                ("Mic off", MIC_OFF)
                            };
                            self.capture_button(
                                &ink,
                                *r,
                                s,
                                hov(*b),
                                Look {
                                    selected: v.mic,
                                    outlined: !v.mic,
                                    label,
                                    ..Default::default()
                                },
                                text,
                                icon,
                            )?;
                        }
                        _ => self.capture_button(
                            &ink,
                            *r,
                            s,
                            hov(*b),
                            Look::default(),
                            "",
                            glyph(*b),
                        )?,
                    }
                }
            }
            if let Some(page) = &v.review {
                let video = v.play.is_some();
                self.capture_text(
                    if video { "Recording" } else { "Screenshot" },
                    page.title,
                    15. * s,
                    true,
                    false,
                    &ink.white,
                    self.fonts.ui(),
                )?;
                if let Some(shot) = &v.shot {
                    self.capture_text(
                        &meta_text(shot),
                        page.meta,
                        12. * s,
                        false,
                        false,
                        &ink.muted,
                        self.fonts.ui(),
                    )?;
                }
                let well = self
                    .d2d
                    .CreateSolidColorBrush(&rgba(0., 0., 0., 0.35), None)?;
                self.d2d
                    .FillRoundedRectangle(&rounded(page.frame, 12. * s), &well);
                if let Some((_, bitmap)) = &self.capture_image {
                    self.d2d.DrawBitmap(
                        bitmap,
                        Some(&rect(page.image)),
                        1.,
                        D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                        None,
                        None,
                    );
                }
                if let (Some(play), Some(t)) = (&v.play, &page.transport) {
                    if !play.playing {
                        // The play sign over the paused frame.
                        let (cx, cy) = (
                            (page.image[0] + page.image[2]) / 2.,
                            (page.image[1] + page.image[3]) / 2.,
                        );
                        let radius = 30. * s;
                        let hot = v.hovered == Some(Button::Play);
                        let disc = self.d2d.CreateSolidColorBrush(
                            &rgba(0., 0., 0., if hot { 0.7 } else { 0.5 }),
                            None,
                        )?;
                        self.d2d.FillEllipse(&ellipse(cx, cy, radius), &disc);
                        self.capture_text(
                            &self.icon_text(glyph(Button::Play)),
                            [
                                cx - radius + 3. * s,
                                cy - radius,
                                cx + radius + 3. * s,
                                cy + radius,
                            ],
                            22. * s,
                            false,
                            true,
                            &ink.white,
                            self.fonts.icons(),
                        )?;
                    }
                    let icon = if play.playing {
                        glyph(Button::Pause)
                    } else {
                        glyph(Button::Play)
                    };
                    self.capture_button(
                        &ink,
                        t.play,
                        s,
                        hov(Button::Play),
                        Look {
                            selected: true,
                            ..Default::default()
                        },
                        "",
                        icon,
                    )?;
                    // The seek bar: a track with the played part and a knob.
                    let cy = (t.seek[1] + t.seek[3]) / 2.;
                    let th = 4. * s;
                    let track = [t.seek[0], cy - th / 2., t.seek[2], cy + th / 2.];
                    let back = self
                        .d2d
                        .CreateSolidColorBrush(&rgba(1., 1., 1., 0.22), None)?;
                    self.d2d
                        .FillRoundedRectangle(&rounded(track, th / 2.), &back);
                    let x = t.seek[0] + (t.seek[2] - t.seek[0]) * play.fraction();
                    self.d2d.FillRoundedRectangle(
                        &rounded([t.seek[0], track[1], x, track[3]], th / 2.),
                        &ink.white,
                    );
                    let knob = if hov(Button::Seek) { 8. } else { 6. } * s;
                    self.d2d.FillEllipse(&ellipse(x, cy, knob), &ink.white);
                    self.capture_text(
                        &play_text(play),
                        t.time,
                        12. * s,
                        false,
                        false,
                        &ink.muted,
                        self.fonts.ui(),
                    )?;
                }
                if let Some(sep) = page.separator {
                    self.d2d.FillRectangle(&rect(sep), &ink.line);
                }
                if page.labels {
                    self.capture_text(
                        "Send to",
                        page.send_label,
                        12. * s,
                        false,
                        false,
                        &ink.muted,
                        self.fonts.ui(),
                    )?;
                }
                for (b, r) in &page.buttons {
                    let look = match b {
                        Button::Play | Button::Seek => continue,
                        Button::Copy => Look {
                            primary: true,
                            label: page.labels,
                            ..Default::default()
                        },
                        Button::SaveAs => Look {
                            selected: true,
                            label: page.labels,
                            ..Default::default()
                        },
                        Button::Done => Look {
                            selected: true,
                            label: true,
                            ..Default::default()
                        },
                        Button::Close => Look::default(),
                        _ => Look {
                            outlined: true,
                            label: page.labels,
                            ..Default::default()
                        },
                    };
                    self.capture_button(&ink, *r, s, hov(*b), look, b.label(), glyph(*b))?;
                }
            }
            if let Some(p) = &v.pill {
                // AWL_120 D2: an inner pill (darker fill, thin light outline).
                let i = p.layout.inner;
                let round = ((i[3] - i[1]) / 2.).min(16. * s);
                let fill = self
                    .d2d
                    .CreateSolidColorBrush(&rgba(0., 0., 0., 0.28), None)?;
                let edge = self
                    .d2d
                    .CreateSolidColorBrush(&rgba(1., 1., 1., 0.16), None)?;
                self.d2d.FillRoundedRectangle(&rounded(i, round), &fill);
                let h = 0.5 * s;
                self.d2d.DrawRoundedRectangle(
                    &rounded([i[0] + h, i[1] + h, i[2] - h, i[3] - h], round - h),
                    &edge,
                    s,
                    None,
                );
                let dot = if p.paused {
                    rgba(0.96, 0.69, 0.2, 1.)
                } else {
                    rgba(0.9, 0.18, 0.18, 1.)
                };
                let dot = self.d2d.CreateSolidColorBrush(&dot, None)?;
                let d = p.layout.dot;
                self.d2d.FillEllipse(
                    &ellipse((d[0] + d[2]) / 2., (d[1] + d[3]) / 2., (d[2] - d[0]) / 2.),
                    &dot,
                );
                if p.expanded {
                    self.capture_text(
                        p.title,
                        p.layout.title,
                        13. * s,
                        true,
                        false,
                        &ink.white,
                        self.fonts.ui(),
                    )?;
                    self.capture_text(
                        &p.detail,
                        p.layout.detail,
                        12. * s,
                        false,
                        false,
                        &ink.muted,
                        self.fonts.ui(),
                    )?;
                    for (button, r) in &p.layout.buttons {
                        let round = (r[3] - r[1]) / 2.;
                        if hov(*button) {
                            self.glass(*r, round, 1., s)?;
                        }
                        let g = match button {
                            Button::Pause if p.paused => glyph(Button::Play),
                            other => glyph(*other),
                        };
                        self.capture_text(
                            &self.icon_text(g),
                            *r,
                            15. * s,
                            false,
                            true,
                            &ink.white,
                            self.fonts.icons(),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod z_order_tests {
    use super::*;
    use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    /// The composed screen colour at `(x, y)` as (r, g, b).
    fn screen(x: i32, y: i32) -> (u8, u8, u8) {
        unsafe {
            let dc = GetDC(None);
            let c = GetPixel(dc, x, y).0;
            ReleaseDC(None, dc);
            (c as u8, (c >> 8) as u8, (c >> 16) as u8)
        }
    }

    /// 0.5.1 bug fix: the picking layer must sit under the border's strips
    /// (the bar is drawn in them). A dedicated topmost test window shows a
    /// pure-red frozen screen; the border pixel must not be the layer's.
    #[test]
    #[ignore = "native: dedicated topmost test window; reads composed screen pixels"]
    fn picking_layer_sits_under_the_border_strips() {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
            let (x0, y0, w, h) = (120, 120, 320, 240);
            let hwnd = CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                w!("STATIC"),
                w!("Synthetic capture z-order"),
                WS_POPUP,
                x0,
                y0,
                w,
                h,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let bounds = Rect {
                x: 0,
                y: 0,
                width: w,
                height: h,
            };
            let field = awl_core::BorderField::new(
                f64::from(w),
                f64::from(h),
                awl_core::BorderSpec::default(),
            )
            .unwrap();
            let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
            let snapshot = field.shader_snapshot(bounds, 96).unwrap();
            let mut renderer = Renderer::new().unwrap();
            let scene = renderer
                .attach_field(hwnd, &frame, &snapshot, renderer.theme.border)
                .unwrap();
            let red: Vec<u8> = (0..w * h).flat_map(|_| [0u8, 0, 255, 255]).collect();
            let layer = renderer
                .open_capture_layer(&scene, &red, w as u32, h as u32)
                .unwrap();
            let model = Capture::new([w as f32, h as f32], 1., 12., Vec::new());
            renderer.draw_capture_layer(&layer, &model).unwrap();
            renderer.composition.Commit().unwrap();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            for _ in 0..10 {
                let _ = windows::Win32::Graphics::Dwm::DwmFlush();
            }
            std::thread::sleep(std::time::Duration::from_millis(300));
            // Inside the left border and in the middle of the window.
            let border = screen(x0 + 3, y0 + h / 2);
            let middle = screen(x0 + w / 2, y0 + h / 2);
            println!("Z border={border:?} middle={middle:?}");
            renderer.close_capture_layer(layer);
            drop(scene);
            let _ = DestroyWindow(hwnd);
            let reddish = |c: (u8, u8, u8)| c.0 > 40 && c.0 > 2 * c.1.max(c.2);
            assert!(reddish(middle), "the layer must show in the middle");
            assert!(
                !reddish(border),
                "the border strip must draw over the layer"
            );
        }
    }
}
