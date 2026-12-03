use super::*;
#[derive(Clone, Copy, Debug)]
pub struct ThemeWipe {
    pub from: awl_core::theme::Theme,
    pub progress: f32,
    pub bounds: Rect,
    pub shape: Option<awl_core::wallpaper_reveal::Shape>,
}
impl Renderer {
    pub(super) fn effective_theme(&self) -> awl_core::theme::Theme {
        self.paint_theme.get().unwrap_or(self.theme)
    }
    fn paint_region(
        &self,
        contours: Vec<Vec<[f32; 2]>>,
        amount: f32,
        paint: &impl Fn() -> Result<()>,
    ) -> Result<()> {
        let wipe = self.theme_wipe.unwrap();
        let b = wipe.bounds;
        let blend =
            |a: [f32; 4], z: [f32; 4]| std::array::from_fn(|i| a[i] + (z[i] - a[i]) * amount);
        let theme = awl_core::theme::Theme {
            border: blend(wipe.from.border, self.theme.border),
            hover: blend(wipe.from.hover, self.theme.hover),
            text: blend(wipe.from.text, self.theme.text),
            themed: true,
        };
        unsafe {
            let geometry = self.factory.CreatePathGeometry()?;
            let sink = geometry.Open()?;
            sink.SetFillMode(D2D1_FILL_MODE_ALTERNATE);
            for contour in contours {
                let points = contour
                    .into_iter()
                    .map(|p| Point {
                        x: b.x as f64 + p[0] as f64,
                        y: b.y as f64 + p[1] as f64,
                    })
                    .collect::<Vec<_>>();
                add_polygon(&sink, &points);
            }
            sink.Close()?;
            let mut mask = D2D1_LAYER_PARAMETERS1 {
                contentBounds: D2D_RECT_F {
                    left: b.x as f32,
                    top: b.y as f32,
                    right: b.right() as f32,
                    bottom: b.bottom() as f32,
                },
                geometricMask: std::mem::ManuallyDrop::new(Some(geometry.cast()?)),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_ALIASED,
                maskTransform: Matrix3x2::identity(),
                opacity: 1.,
                ..Default::default()
            };
            self.d2d.PushLayer(&mask, None);
            std::mem::ManuallyDrop::drop(&mut mask.geometricMask);
            self.paint_theme.set(Some(theme));
            let result = paint();
            self.paint_theme.set(None);
            self.d2d.PopLayer();
            result
        }
    }
    // Narrow complementary color bands share the shader's opacity ramp.
    fn paint_wipe(&self, paint: impl Fn() -> Result<()>) -> Result<()> {
        let Some(wipe) = self.theme_wipe else {
            return paint();
        };
        if wipe.progress <= 0. || wipe.progress >= 1. {
            self.paint_theme.set(Some(if wipe.progress <= 0. {
                wipe.from
            } else {
                self.theme
            }));
            let result = paint();
            self.paint_theme.set(None);
            return result;
        }
        let b = wipe.bounds;
        if let Some(shape) = wipe.shape {
            let mask = shape.frame(b.width as f32, b.height as f32, wipe.progress);
            self.paint_region(
                vec![
                    vec![
                        [0., 0.],
                        [b.width as f32, 0.],
                        [b.width as f32, b.height as f32],
                        [0., b.height as f32],
                    ],
                    mask.contour(0.),
                ],
                0.,
                &paint,
            )?;
            for i in 0..24 {
                let low = i as f32 / 24.;
                let high = (i + 1) as f32 / 24.;
                let t = (low + high) / 2.;
                self.paint_region(
                    vec![mask.contour(low), mask.contour(high)],
                    t * t * (3. - 2. * t),
                    &paint,
                )?;
            }
            self.paint_region(vec![mask.contour(1.)], 1., &paint)?;
            return Ok(());
        }
        let width = awl_core::theme::WIPE_FEATHER;
        let front = wipe.progress * (1. + width) - width / 2.;
        let mut cuts = vec![0.];
        for i in 0..=24 {
            cuts.push((front - width / 2. + width * i as f32 / 24.).clamp(0., 1.));
        }
        cuts.push(1.);
        for pair in cuts.windows(2) {
            let (low, high) = (pair[0], pair[1]);
            if high <= low {
                continue;
            }
            let amount = awl_core::theme::wipe_blend((low + high) / 2., wipe.progress);
            let contours = [high, low]
                .into_iter()
                .filter(|p| *p > 0.)
                .map(|p| awl_core::theme::wipe_polygon(b.width as f32, b.height as f32, p))
                .collect();
            self.paint_region(contours, amount, &paint)?;
        }
        Ok(())
    }
    pub(super) fn draw_themed_home(&self) -> Result<()> {
        self.paint_wipe(|| self.draw_home_dock())
    }
    pub(super) unsafe fn fill_themed_field(
        &self,
        path: &ID2D1PathGeometry1,
        brush: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        unsafe {
            if self.theme_wipe.is_none() {
                self.d2d.FillGeometry(path, brush, None);
                return Ok(());
            }
            self.paint_wipe(|| {
                let c = self.effective_theme().border;
                let brush = self.d2d.CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: c[0],
                        g: c[1],
                        b: c[2],
                        a: c[3],
                    },
                    None,
                )?;
                self.d2d.FillGeometry(path, &brush, None);
                Ok(())
            })
        }
    }
}
