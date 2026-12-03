//! Awl Capture's temporary full-monitor layer (AWL_CAPTURE_SCREENSHOTS.md,
//! owner decision 2026-12-03): one extra visual in the monitor's existing
//! overlay, present only while Awl Capture is open. It shows the frozen
//! screen, dimmed, with the picking bar or the review page.
use super::*;
use awl_core::capture::{Button, Capture, Phase, Target, meta_text, size_text};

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
/// Segoe Fluent Icons code points used by the layer.
fn glyph(b: Button) -> u16 {
    match b {
        Button::Target(Target::Full) => 0xE7F4,
        Button::Target(Target::Window) => 0xE8A7,
        Button::Target(Target::Region) => 0xE7A8,
        Button::Capture => 0xE722,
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
    }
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
            let button = |b: Button,
                          r: [f32; 4],
                          selected: bool,
                          primary: bool,
                          outlined: bool,
                          enabled: bool,
                          label: bool|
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
                    let text = b.label();
                    if !label || text.is_empty() {
                        let g = String::from_utf16_lossy(&[glyph(b)]);
                        self.capture_text(&g, r, 16. * s, false, true, ink, icons)?;
                    } else {
                        let g = String::from_utf16_lossy(&[glyph(b)]);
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
                    for (b, r) in &bar.buttons {
                        match b {
                            Button::Target(t) => {
                                button(*b, *r, *t == c.target, false, false, true, bar.labels)?
                            }
                            Button::Capture => {
                                button(*b, *r, false, true, false, c.capture_enabled(), true)?
                            }
                            _ => button(*b, *r, false, false, false, true, false)?,
                        }
                    }
                    if bar.hint[3] > top {
                        let hint_text = c.target.hint();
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
                Phase::Review => {
                    dim(0.55, None)?;
                    let page = c.review();
                    self.d2d.PushAxisAlignedClip(
                        &rect([0., top, w, h]),
                        D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    );
                    self.capture_panel(page.shape, top, s, &panel)?;
                    self.capture_text(
                        "Screenshot",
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
