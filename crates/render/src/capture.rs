//! Awl Capture's temporary full-monitor layer (AWL_CAPTURE_SCREENSHOTS.md,
//! owner decision 2026-12-03): one extra visual in the monitor's existing
//! overlay, present only while Awl Capture is open. It shows the frozen
//! screen, dimmed, with the picking bar or the review page.
use super::*;
use awl_core::capture::{Button, Capture, Mode, Phase, Target, meta_text, size_text};

pub struct CaptureLayer {
    chain: IDXGISwapChain1,
    visual: IDCompositionVisual,
    root: Option<IDCompositionVisual>,
    frozen: ID2D1Bitmap1,
    shot: Option<ID2D1Bitmap1>,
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
/// Segoe Fluent Icons code points used by the layer and the pill.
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
    }
}
/// The microphone-off glyph.
const MIC_OFF: u16 = 0xEC54;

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
    /// Create the layer over `scene` for a frozen `width`×`height` screen
    /// (opaque BGRA). Nothing shows until the first draw.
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
                shot: None,
                width,
                height,
            };
            self.keep_capture_on_top(scene, &mut layer)?;
            Ok(layer)
        }
    }
    /// Re-attach the layer when the scene's root was replaced (a strip size
    /// change rebuilds it); otherwise nothing.
    pub fn keep_capture_on_top(&self, scene: &FrameScene, layer: &mut CaptureLayer) -> Result<()> {
        if layer.root.as_ref().map(|r| r.as_raw()) == Some(scene._root.as_raw()) {
            return Ok(());
        }
        unsafe {
            if let Some(old) = layer.root.take() {
                let _ = old.RemoveVisual(&layer.visual);
            }
            scene._root.AddVisual(&layer.visual, true, None)?;
            self.composition.Commit()?;
        }
        layer.root = Some(scene._root.clone());
        Ok(())
    }
    /// The taken image shown in the review page's preview.
    pub fn set_capture_shot(
        &self,
        layer: &mut CaptureLayer,
        pixels: &[u8],
        width: u32,
        height: u32,
    ) -> Result<()> {
        layer.shot = Some(self.bitmap_from(pixels, width, height)?);
        Ok(())
    }
    /// Remove the layer; the overlay shows its strips again.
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
            self.paint_capture(&target, &layer.frozen, layer.shot.as_ref(), capture)?;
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
    /// Preview export (K6): the layer painted into a CPU-readable bitmap,
    /// written as raw BGRA.
    pub fn export_capture(
        &self,
        frozen: (&[u8], u32, u32),
        shot: Option<(&[u8], u32, u32)>,
        capture: &Capture,
        output: &std::path::Path,
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let (pixels, width, height) = frozen;
        let frozen = self.bitmap_from(pixels, width, height)?;
        let shot = shot
            .map(|(p, w, h)| self.bitmap_from(p, w, h))
            .transpose()?;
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
            self.paint_capture(&target, &frozen, shot.as_ref(), capture)?;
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
            let f = self.text_factory.CreateTextFormat(
                font,
                None,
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
    /// A section-coloured panel hanging from the border at `top`, with
    /// concave fillets into the border and rounded lower corners.
    fn capture_panel(
        &self,
        shape: [f32; 4],
        top: f32,
        s: f32,
        fill: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        let bottom = shape[3];
        if bottom <= top {
            return Ok(());
        }
        let r = (22. * s).min((bottom - top) / 2.);
        let f = (20. * s).min(bottom - top);
        let v = |x: f32, y: f32| Vector2 { X: x, Y: y };
        unsafe {
            let path = self.factory.CreatePathGeometry()?;
            let sink = path.Open()?;
            let (x0, x1) = (shape[0], shape[2]);
            sink.BeginFigure(v(x0 - f, top), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(v(x1 + f, top));
            sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT {
                point1: v(x1, top),
                point2: v(x1, top + f),
            });
            sink.AddLine(v(x1, bottom - r));
            sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT {
                point1: v(x1, bottom),
                point2: v(x1 - r, bottom),
            });
            sink.AddLine(v(x0 + r, bottom));
            sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT {
                point1: v(x0, bottom),
                point2: v(x0, bottom - r),
            });
            sink.AddLine(v(x0, top + f));
            sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT {
                point1: v(x0, top),
                point2: v(x0 - f, top),
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            self.d2d.FillGeometry(&path, fill, None);
        }
        Ok(())
    }
    fn paint_capture(
        &self,
        target: &ID2D1Bitmap1,
        frozen: &ID2D1Bitmap1,
        shot: Option<&ID2D1Bitmap1>,
        c: &Capture,
    ) -> Result<()> {
        let s = c.scale;
        let (w, h) = (c.size[0], c.size[1]);
        let top = c.top * s;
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
            let result = self.paint_capture_ui(c, shot, s, w, h, top);
            let end = self.d2d.EndDraw(None, None);
            self.d2d.SetTarget(None);
            result?;
            end?;
        }
        Ok(())
    }
    fn paint_capture_ui(
        &self,
        c: &Capture,
        shot: Option<&ID2D1Bitmap1>,
        s: f32,
        w: f32,
        h: f32,
        top: f32,
    ) -> Result<()> {
        unsafe { self.paint_capture_ui_inner(c, shot, s, w, h, top) }
    }
    // The closures keep their own unsafe blocks for readability.
    #[allow(unused_unsafe)]
    unsafe fn paint_capture_ui_inner(
        &self,
        c: &Capture,
        shot: Option<&ID2D1Bitmap1>,
        s: f32,
        w: f32,
        h: f32,
        top: f32,
    ) -> Result<()> {
        unsafe {
            let theme = self.effective_theme();
            let brush =
                |color: D2D1_COLOR_F| unsafe { self.d2d.CreateSolidColorBrush(&color, None) };
            let white = brush(rgba(1., 1., 1., 1.))?;
            let muted = brush(rgba(1., 1., 1., 0.68))?;
            let dark = brush(rgba(0.07, 0.07, 0.075, 1.))?;
            let panel = brush(rgba(
                theme.border[0],
                theme.border[1],
                theme.border[2],
                0.95,
            ))?;
            let plate = brush(rgba(1., 1., 1., 0.12))?;
            let segoe = w!("Segoe UI");
            let icons = w!("Segoe Fluent Icons");
            let hovered = c.hovered_button();
            let dim = |a: f32, keep: Option<[f32; 4]>| -> Result<()> {
                let shade = brush(rgba(0., 0., 0., a))?;
                unsafe {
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
                }
                Ok(())
            };
            let rounded = |r: [f32; 4], radius: f32| D2D1_ROUNDED_RECT {
                rect: rect(r),
                radiusX: radius,
                radiusY: radius,
            };
            // A button: hover glass, an optional plate, its glyph and label.
            let labelled = |b: Button,
                            r: [f32; 4],
                            selected: bool,
                            primary: bool,
                            outlined: bool,
                            enabled: bool,
                            label: bool,
                            text: &str,
                            icon: u16|
             -> Result<()> {
                unsafe {
                    let radius = 12. * s;
                    if primary {
                        let fill = brush(rgba(1., 1., 1., if enabled { 1. } else { 0.4 }))?;
                        self.d2d.FillRoundedRectangle(&rounded(r, radius), &fill);
                    } else if selected {
                        self.d2d.FillRoundedRectangle(&rounded(r, radius), &plate);
                    } else if outlined {
                        let line = brush(rgba(1., 1., 1., 0.22))?;
                        self.d2d.DrawRoundedRectangle(
                            &rounded([r[0] + 0.5, r[1] + 0.5, r[2] - 0.5, r[3] - 0.5], radius),
                            &line,
                            1. * s,
                            None,
                        );
                    }
                    if hovered == Some(b) && enabled && !primary {
                        self.glass(r, radius, 1., s)?;
                    }
                    let ink = if primary {
                        &dark
                    } else if selected || outlined || hovered == Some(b) {
                        &white
                    } else {
                        &muted
                    };
                    if !label || text.is_empty() {
                        let g = String::from_utf16_lossy(&[icon]);
                        self.capture_text(&g, r, 16. * s, false, true, ink, icons)?;
                    } else {
                        let g = String::from_utf16_lossy(&[icon]);
                        let gx = r[0] + 13. * s;
                        self.capture_text(
                            &g,
                            [gx, r[1], gx + 18. * s, r[3]],
                            15. * s,
                            false,
                            true,
                            ink,
                            icons,
                        )?;
                        self.capture_text(
                            text,
                            [gx + 26. * s, r[1], r[2] - 8. * s, r[3]],
                            13. * s,
                            selected || primary,
                            false,
                            ink,
                            segoe,
                        )?;
                    }
                }
                Ok(())
            };
            let button = |b: Button,
                          r: [f32; 4],
                          selected: bool,
                          primary: bool,
                          outlined: bool,
                          enabled: bool,
                          label: bool|
             -> Result<()> {
                labelled(
                    b,
                    r,
                    selected,
                    primary,
                    outlined,
                    enabled,
                    label,
                    b.label(),
                    glyph(b),
                )
            };
            match c.phase {
                Phase::Picking => {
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
                        self.d2d.DrawRectangle(&rect(inset), &white, line, None);
                        if c.target == Target::Region {
                            let g = 5. * s;
                            for (x, y) in [(k[0], k[1]), (k[2], k[1]), (k[0], k[3]), (k[2], k[3])] {
                                self.d2d.FillRoundedRectangle(
                                    &rounded([x - g, y - g, x + g, y + g], 3. * s),
                                    &white,
                                );
                            }
                            let label = size_text(
                                (k[2] - k[0]).round() as u32,
                                (k[3] - k[1]).round() as u32,
                            );
                            let lw = (16 + 8 * label.chars().count()) as f32 * s;
                            let ly = if k[1] - 34. * s >= top {
                                k[1] - 34. * s
                            } else {
                                k[1] + 8. * s
                            };
                            let lx = k[0].min(w - lw).max(0.);
                            let tag = [lx, ly, lx + lw, ly + 26. * s];
                            self.d2d.FillRoundedRectangle(&rounded(tag, 8. * s), &panel);
                            self.capture_text(&label, tag, 12. * s, true, true, &white, segoe)?;
                        }
                    }
                    let bar = c.bar();
                    self.d2d.PushAxisAlignedClip(
                        &rect([0., top, w, h]),
                        D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    );
                    self.capture_panel(bar.shape, top, s, &panel)?;
                    let sep = brush(rgba(1., 1., 1., 0.12))?;
                    self.d2d.FillRectangle(&rect(bar.separator), &sep);
                    for sep_r in &bar.separators {
                        if *sep_r != bar.separator {
                            self.d2d.FillRectangle(&rect(*sep_r), &sep);
                        }
                    }
                    let quality = format!("{}p", c.quality);
                    for (b, r) in &bar.buttons {
                        match b {
                            Button::Mode(m) => {
                                button(*b, *r, *m == c.mode, false, false, true, bar.labels)?
                            }
                            Button::Target(t) => {
                                button(*b, *r, *t == c.target, false, false, true, bar.labels)?
                            }
                            Button::Capture => {
                                button(*b, *r, false, true, false, c.capture_enabled(), true)?
                            }
                            Button::Record => {
                                let on = c.capture_enabled();
                                labelled(
                                    *b,
                                    *r,
                                    false,
                                    true,
                                    false,
                                    on,
                                    true,
                                    "Record",
                                    glyph(*b),
                                )?;
                                // The record dot in red over the dark glyph.
                                let red = brush(rgba(0.86, 0.16, 0.16, if on { 1. } else { 0.5 }))?;
                                let d = 5. * s;
                                let (cx, cy) = (r[0] + 22. * s, (r[1] + r[3]) / 2.);
                                self.d2d.FillEllipse(
                                    &D2D1_ELLIPSE {
                                        point: Vector2 { X: cx, Y: cy },
                                        radiusX: d,
                                        radiusY: d,
                                    },
                                    &red,
                                );
                            }
                            Button::Quality => {
                                // Its text is the quality; the chevron follows.
                                let open = c.menu_open;
                                labelled(*b, *r, open, false, !open, true, false, "", 0)?;
                                let ink = &white;
                                let tw = if bar.labels {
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
                                    ink,
                                    segoe,
                                )?;
                                if bar.labels {
                                    let g = String::from_utf16_lossy(&[glyph(*b)]);
                                    self.capture_text(
                                        &g,
                                        [r[2] - 30. * s, r[1], r[2] - 8. * s, r[3]],
                                        10. * s,
                                        false,
                                        true,
                                        ink,
                                        icons,
                                    )?;
                                }
                            }
                            Button::Mic => {
                                let (text, icon) = if c.mic {
                                    ("Mic on", glyph(*b))
                                } else {
                                    ("Mic off", MIC_OFF)
                                };
                                labelled(
                                    *b, *r, c.mic, false, !c.mic, true, bar.labels, text, icon,
                                )?
                            }
                            _ => button(*b, *r, false, false, false, true, false)?,
                        }
                    }
                    if let Some(m) = c.menu() {
                        self.d2d
                            .FillRoundedRectangle(&rounded(m.bounds, 14. * s), &panel);
                        for (b, r) in &m.items {
                            let Button::QualityItem(q) = b else { continue };
                            let chosen = *q == c.quality;
                            if chosen {
                                self.d2d.FillRoundedRectangle(&rounded(*r, 9. * s), &plate);
                            }
                            if hovered == Some(*b) {
                                self.glass(*r, 9. * s, 1., s)?;
                            }
                            let native = c.qualities.last() == Some(q)
                                && !awl_core::capture::QUALITIES.contains(q);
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
                                if chosen { &white } else { &muted },
                                segoe,
                            )?;
                            if chosen {
                                let g = String::from_utf16_lossy(&[glyph(*b)]);
                                self.capture_text(
                                    &g,
                                    [r[2] - 28. * s, r[1], r[2] - 8. * s, r[3]],
                                    12. * s,
                                    false,
                                    true,
                                    &white,
                                    icons,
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
                        self.capture_text(hint_text, pill, 12. * s, false, true, &muted, segoe)?;
                    }
                    self.d2d.PopAxisAlignedClip();
                }
                Phase::Recording => {}
                Phase::Review => {
                    dim(0.55, None)?;
                    let page = c.review();
                    self.d2d.PushAxisAlignedClip(
                        &rect([0., top, w, h]),
                        D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    );
                    self.capture_panel(page.shape, top, s, &panel)?;
                    let video = c.shot.as_ref().is_some_and(|x| x.video.is_some());
                    self.capture_text(
                        if video { "Recording" } else { "Screenshot" },
                        page.title,
                        15. * s,
                        true,
                        false,
                        &white,
                        segoe,
                    )?;
                    if let Some(shot_info) = &c.shot {
                        self.capture_text(
                            &meta_text(shot_info),
                            page.meta,
                            12. * s,
                            false,
                            false,
                            &muted,
                            segoe,
                        )?;
                    }
                    let well = brush(rgba(0., 0., 0., 0.35))?;
                    self.d2d
                        .FillRoundedRectangle(&rounded(page.frame, 12. * s), &well);
                    if let Some(bitmap) = shot {
                        self.d2d.DrawBitmap(
                            bitmap,
                            Some(&rect(page.image)),
                            1.,
                            D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                            None,
                            None,
                        );
                    }
                    if video {
                        let (cx, cy) = (
                            (page.image[0] + page.image[2]) / 2.,
                            (page.image[1] + page.image[3]) / 2.,
                        );
                        let radius = 30. * s;
                        let disc = brush(rgba(
                            0.,
                            0.,
                            0.,
                            if hovered == Some(Button::Play) {
                                0.7
                            } else {
                                0.5
                            },
                        ))?;
                        self.d2d.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: Vector2 { X: cx, Y: cy },
                                radiusX: radius,
                                radiusY: radius,
                            },
                            &disc,
                        );
                        let g = String::from_utf16_lossy(&[glyph(Button::Play)]);
                        self.capture_text(
                            &g,
                            [
                                cx - radius + 3. * s,
                                cy - radius,
                                cx + radius + 3. * s,
                                cy + radius,
                            ],
                            22. * s,
                            false,
                            true,
                            &white,
                            icons,
                        )?;
                    }
                    if let Some(sep) = page.separator {
                        let line = brush(rgba(1., 1., 1., 0.12))?;
                        self.d2d.FillRectangle(&rect(sep), &line);
                    }
                    self.capture_text(
                        "Send to",
                        page.send_label,
                        12. * s,
                        false,
                        false,
                        &muted,
                        segoe,
                    )?;
                    for (b, r) in &page.buttons {
                        match b {
                            Button::Copy => button(*b, *r, false, true, false, true, true)?,
                            Button::SaveAs | Button::Done => {
                                button(*b, *r, true, false, false, true, true)?
                            }
                            Button::Play => {}
                            _ => button(*b, *r, false, false, true, true, true)?,
                        }
                    }
                    self.d2d.PopAxisAlignedClip();
                }
            }
            Ok(())
        }
    }
}

/// The recording pill's surface (AWL_CAPTURE_SCREENSHOTS.md step 2): one
/// small visual in the monitor's overlay, present only while recording,
/// sized to the expanded pill.
pub struct PillLayer {
    chain: IDXGISwapChain1,
    visual: IDCompositionVisual,
    root: Option<IDCompositionVisual>,
    /// Where the surface sits on the monitor (pixels).
    pub bounds: [f32; 4],
}

impl Renderer {
    pub fn open_pill_layer(&self, scene: &FrameScene, bounds: [f32; 4]) -> Result<PillLayer> {
        let width = (bounds[2] - bounds[0]).ceil().max(1.) as u32;
        let height = (bounds[3] - bounds[1]).ceil().max(1.) as u32;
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
            visual.SetOffsetX2(bounds[0].floor())?;
            visual.SetOffsetY2(bounds[1].floor())?;
            let mut layer = PillLayer {
                chain,
                visual,
                root: None,
                bounds: [
                    bounds[0].floor(),
                    bounds[1].floor(),
                    bounds[0].floor() + width as f32,
                    bounds[1].floor() + height as f32,
                ],
            };
            self.keep_pill_on_top(scene, &mut layer)?;
            Ok(layer)
        }
    }
    pub fn keep_pill_on_top(&self, scene: &FrameScene, layer: &mut PillLayer) -> Result<()> {
        if layer.root.as_ref().map(|r| r.as_raw()) == Some(scene._root.as_raw()) {
            return Ok(());
        }
        unsafe {
            if let Some(old) = layer.root.take() {
                let _ = old.RemoveVisual(&layer.visual);
            }
            scene._root.AddVisual(&layer.visual, true, None)?;
            self.composition.Commit()?;
        }
        layer.root = Some(scene._root.clone());
        Ok(())
    }
    pub fn close_pill_layer(&self, layer: PillLayer) {
        unsafe {
            if let Some(root) = &layer.root {
                let _ = root.RemoveVisual(&layer.visual);
            }
            let _ = self.composition.Commit();
        }
    }
    pub fn draw_pill(&mut self, layer: &PillLayer, capture: &Capture) -> Result<()> {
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
            self.d2d.SetTarget(&target);
            self.d2d.BeginDraw();
            self.d2d.Clear(Some(&rgba(0., 0., 0., 0.)));
            self.d2d
                .SetTransform(&Matrix3x2::translation(-layer.bounds[0], -layer.bounds[1]));
            let result = self.paint_pill(capture);
            self.d2d.SetTransform(&Matrix3x2::identity());
            let end = self.d2d.EndDraw(None, None);
            self.d2d.SetTarget(None);
            drop(target);
            drop(surface);
            result?;
            end?;
            layer
                .chain
                .Present1(1, DXGI_PRESENT(0), &DXGI_PRESENT_PARAMETERS::default())
                .ok()?;
        }
        self.presents += 1;
        Ok(())
    }
    /// Preview export (R8): the pill painted over `backdrop` (a full
    /// monitor, opaque BGRA), written as raw BGRA.
    pub fn export_pill(
        &self,
        backdrop: (&[u8], u32, u32),
        capture: &Capture,
        output: &std::path::Path,
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let (pixels, width, height) = backdrop;
        let back = self.bitmap_from(pixels, width, height)?;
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
            self.d2d.SetTarget(&target);
            self.d2d.BeginDraw();
            self.d2d.SetTransform(&Matrix3x2::identity());
            self.d2d.DrawBitmap(
                &back,
                Some(&rect([0., 0., width as f32, height as f32])),
                1.,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                None,
                None,
            );
            let result = self.paint_pill(capture);
            let end = self.d2d.EndDraw(None, None);
            self.d2d.SetTarget(None);
            result?;
            end?;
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
    fn paint_pill(&self, c: &Capture) -> Result<()> {
        let s = c.scale;
        let p = c.pill_layout();
        let theme = self.effective_theme();
        unsafe {
            let brush = |color: D2D1_COLOR_F| self.d2d.CreateSolidColorBrush(&color, None);
            let panel = brush(rgba(
                theme.border[0],
                theme.border[1],
                theme.border[2],
                0.95,
            ))?;
            let line = brush(rgba(1., 1., 1., 0.14))?;
            let white = brush(rgba(1., 1., 1., 1.))?;
            let muted = brush(rgba(1., 1., 1., 0.68))?;
            let b = p.bounds;
            let radius = (b[3] - b[1]) / 2.;
            let shape = D2D1_ROUNDED_RECT {
                rect: rect(b),
                radiusX: radius,
                radiusY: radius,
            };
            self.d2d.FillRoundedRectangle(&shape, &panel);
            self.d2d.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect([b[0] + 0.5, b[1] + 0.5, b[2] - 0.5, b[3] - 0.5]),
                    radiusX: radius - 0.5,
                    radiusY: radius - 0.5,
                },
                &line,
                1. * s,
                None,
            );
            let dot = if c.pill.paused {
                rgba(0.96, 0.69, 0.2, 1.)
            } else {
                rgba(0.9, 0.18, 0.18, 1.)
            };
            let dot = brush(dot)?;
            let d = p.dot;
            self.d2d.FillEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 {
                        X: (d[0] + d[2]) / 2.,
                        Y: (d[1] + d[3]) / 2.,
                    },
                    radiusX: (d[2] - d[0]) / 2.,
                    radiusY: (d[3] - d[1]) / 2.,
                },
                &dot,
            );
            if !c.pill.expanded {
                return Ok(());
            }
            let segoe = w!("Segoe UI");
            let icons = w!("Segoe Fluent Icons");
            self.capture_text(c.pill.title(), p.title, 13. * s, true, false, &white, segoe)?;
            self.capture_text(
                &c.pill.detail(),
                p.detail,
                12. * s,
                false,
                false,
                &muted,
                segoe,
            )?;
            let hovered = c.hovered_button();
            for (button, r) in &p.buttons {
                let round = (r[3] - r[1]) / 2.;
                if hovered == Some(*button) {
                    self.glass(*r, round, 1., s)?;
                }
                let g = match button {
                    Button::Pause if c.pill.paused => glyph(Button::Play),
                    other => glyph(*other),
                };
                let g = String::from_utf16_lossy(&[g]);
                self.capture_text(&g, *r, 15. * s, false, true, &white, icons)?;
            }
        }
        Ok(())
    }
}
