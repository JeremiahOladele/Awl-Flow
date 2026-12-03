//! Awl Capture session on one monitor (AWL_CAPTURE_SCREENSHOTS.md): the
//! frozen screen, the temporary layer, picking, taking, saving and the
//! review page's actions. Logs hold outcomes and counts only.
use awl_core::capture::{Button, Capture, Pointer, Shot};
use awl_platform::{Overlay, capture as platform, pointer::Kind};
use awl_render::{CaptureLayer, FrameScene, Renderer};
use std::io::Write;
use std::path::PathBuf;

pub struct Session {
    pub monitor: usize,
    pub model: Capture,
    frozen: platform::Image,
    layer: Option<CaptureLayer>,
    taken: Option<platform::Image>,
    saved: Option<PathBuf>,
    /// The layer needs painting.
    pub dirty: bool,
}

/// What main does after a session step.
#[derive(Default)]
pub struct Step {
    pub changed: bool,
    pub close: bool,
}

impl Session {
    /// Grab monitor `i` (Awl included), list its windows and put up the layer.
    pub fn open(
        i: usize,
        overlays: &[Overlay],
        scene: &FrameScene,
        renderer: &Renderer,
        top_dip: f32,
    ) -> Result<Self, String> {
        let o = &overlays[i];
        let own: Vec<_> = overlays.iter().map(|o| o.hwnd).collect();
        let frozen = platform::grab(o.monitor.bounds, &own).map_err(|e| e.to_string())?;
        let windows = platform::windows(o.monitor.bounds, &own)
            .into_iter()
            .map(|r| [r.x as f32, r.y as f32, r.right() as f32, r.bottom() as f32])
            .collect();
        let scale = o.dpi as f32 / 96.;
        let model = Capture::new(
            [frozen.width as f32, frozen.height as f32],
            scale,
            top_dip,
            windows,
        );
        let layer = renderer
            .open_capture_layer(scene, &frozen.pixels, frozen.width, frozen.height)
            .map_err(|e| e.to_string())?;
        o.lock_full_region(true).map_err(|e| e.to_string())?;
        Ok(Self {
            monitor: i,
            model,
            frozen,
            layer: Some(layer),
            taken: None,
            saved: None,
            dirty: true,
        })
    }
    pub fn pointer(
        &mut self,
        kind: Kind,
        x: f32,
        y: f32,
        overlay: &Overlay,
        renderer: &Renderer,
        log: &mut impl Write,
    ) -> Step {
        let kind = match kind {
            Kind::Down => Pointer::Down,
            Kind::Up => Pointer::Up,
            Kind::Cancel => Pointer::Cancel,
            Kind::Leave => Pointer::Leave,
            Kind::Move | Kind::Hover => Pointer::Move,
        };
        let out = self.model.pointer(kind, x, y);
        let mut step = Step {
            changed: out.changed,
            close: out.close,
        };
        if let Some(area) = out.take {
            self.take(area, renderer, log);
            step.changed = true;
        }
        if let Some(action) = out.action {
            self.action(action, overlay, log);
            step.changed = true;
        }
        self.dirty |= step.changed;
        step
    }
    fn take(&mut self, area: [i32; 4], renderer: &Renderer, log: &mut impl Write) {
        let image = self.frozen.crop(area);
        if image.width == 0 || image.height == 0 {
            return;
        }
        let saved = platform::screenshots_folder().ok().and_then(|folder| {
            let path = platform::unique_path(&folder, &platform::local_stamp());
            platform::save_png(&path, &image).ok().map(|b| (path, b))
        });
        let _ = writeln!(
            log,
            "capture taken target={:?} width={} height={} saved={}",
            self.model.target,
            image.width,
            image.height,
            saved.is_some()
        );
        let bytes = saved.as_ref().map(|s| s.1);
        self.saved = saved.map(|s| s.0);
        if let Some(layer) = &mut self.layer {
            let _ = renderer.set_capture_shot(layer, &image.pixels, image.width, image.height);
        }
        self.model.show_review(Shot {
            size: [image.width, image.height],
            bytes,
            note: None,
        });
        self.taken = Some(image);
    }
    fn action(&mut self, action: Button, overlay: &Overlay, log: &mut impl Write) {
        let note = match action {
            Button::Copy => match self
                .taken
                .as_ref()
                .map(|t| platform::copy_image(overlay.hwnd, t))
            {
                Some(Ok(())) => "Copied to the clipboard",
                _ => "Couldn't copy to the clipboard",
            },
            Button::SaveAs => match &self.saved {
                Some(path) => {
                    platform::save_as(path.clone(), platform::current_thread());
                    "Choose where to save a copy…"
                }
                None => "Couldn't save: the screenshot isn't on disk",
            },
            Button::Compressor => "Compressor comes later",
            Button::Converter => "Converter comes later",
            _ => return,
        };
        let _ = writeln!(log, "capture action={action:?}");
        self.model.note(note);
    }
    /// The Save as… dialog finished.
    pub fn save_as_done(&mut self, outcome: platform::SaveAs) {
        match outcome {
            platform::SaveAs::Saved => self.model.note("Saved a copy"),
            platform::SaveAs::Failed => self.model.note("Couldn't save a copy"),
            platform::SaveAs::Cancelled => {
                if let Some(shot) = &mut self.model.shot {
                    shot.note = None;
                }
            }
        }
        self.dirty = true;
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        let moving = self.model.active();
        self.model.advance(dt);
        self.dirty |= moving;
        self.model.active()
    }
    /// Keep the layer above a rebuilt scene and paint it when needed.
    pub fn draw(
        &mut self,
        renderer: &mut Renderer,
        scene: Option<&FrameScene>,
    ) -> Result<(), String> {
        let Some(layer) = &mut self.layer else {
            return Ok(());
        };
        if let Some(scene) = scene {
            renderer
                .keep_capture_on_top(scene, layer)
                .map_err(|e| e.to_string())?;
        }
        if std::mem::take(&mut self.dirty) {
            renderer
                .draw_capture_layer(layer, &self.model)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    /// Remove the layer and give the overlay its own region back.
    pub fn close(mut self, renderer: &Renderer, overlay: &Overlay) {
        if let Some(layer) = self.layer.take() {
            renderer.close_capture_layer(layer);
        }
        let _ = overlay.lock_full_region(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use awl_config::Config;
    use awl_core::{BorderField, FrameGeometry, Rect, capture::Target};
    /// AWL_CAPTURE_SCREENSHOTS.md K6: the layer over a synthetic frozen
    /// screen (generated backdrop, two plain test windows and Awl's real
    /// border), written as PNG under target/ for review by eye.
    #[test]
    #[ignore = "native synthetic: capture layer previews; generated pixels only"]
    fn capture_layer_review_exports() {
        let _apartment = awl_platform::Apartment::new().unwrap();
        let c = Config::load(None).unwrap();
        let renderer = Renderer::new().unwrap();
        let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/capture-previews");
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        let mut count = 0;
        for (w, h, scale) in [(1600u32, 900u32, 1f32), (1280, 800, 1.25)] {
            // Backdrop: a dark blue gradient with two grey "windows".
            let mut pixels = Vec::with_capacity((w * h * 4) as usize);
            let windows = [
                [
                    0.08 * w as f32,
                    0.12 * h as f32,
                    0.45 * w as f32,
                    0.6 * h as f32,
                ],
                [
                    0.4 * w as f32,
                    0.25 * h as f32,
                    0.9 * w as f32,
                    0.85 * h as f32,
                ],
            ];
            for y in 0..h {
                for x in 0..w {
                    let t = y as f32 / h as f32;
                    let mut p = [
                        (40. + 60. * t) as u8,
                        (24. + 30. * t) as u8,
                        (12. + 10. * t) as u8,
                        255,
                    ];
                    for (n, r) in windows.iter().enumerate().rev() {
                        let (xf, yf) = (x as f32, y as f32);
                        if xf >= r[0] && xf < r[2] && yf >= r[1] && yf < r[3] {
                            let v = if yf < r[1] + 32. {
                                44
                            } else {
                                30 + 4 * n as u8
                            };
                            p = [v, v, v, 255];
                            break;
                        }
                    }
                    pixels.extend_from_slice(&p);
                }
            }
            // Awl's border from the production shader, composited on top.
            let (wd, hd) = (
                f64::from(w) / f64::from(scale),
                f64::from(h) / f64::from(scale),
            );
            let field = BorderField::new(wd, hd, c.border_spec(wd, hd).unwrap()).unwrap();
            let bounds = Rect {
                x: 0,
                y: 0,
                width: w as i32,
                height: h as i32,
            };
            let dpi = (96. * scale) as u32;
            let frame = FrameGeometry::from_field(bounds, dpi, &field).unwrap();
            let snapshot = field.shader_snapshot(bounds, dpi).unwrap();
            let border = out.join("border.bgra");
            renderer
                .export_shader_frame(&frame, &snapshot, [0.03, 0.03, 0.035, 1.], &border)
                .unwrap();
            let over = std::fs::read(&border).unwrap();
            for (d, s) in pixels.chunks_exact_mut(4).zip(over.chunks_exact(4)) {
                let a = f32::from(s[3]) / 255.;
                for k in 0..3 {
                    d[k] = (f32::from(s[k]) + f32::from(d[k]) * (1. - a)).round() as u8;
                }
            }
            let frozen = platform::Image {
                pixels,
                width: w,
                height: h,
            };
            let areas: Vec<[f32; 4]> = windows.to_vec();
            let fresh = || {
                let mut m = Capture::new([w as f32, h as f32], scale, 12., areas.clone());
                while m.advance(1. / 60.) {}
                m
            };
            let mut shots: Vec<(String, Capture, Option<platform::Image>)> = Vec::new();
            let mut region = fresh();
            let (fw, fh) = (w as f32, h as f32);
            region.pointer(Pointer::Down, 0.3 * fw, 0.35 * fh);
            region.pointer(Pointer::Move, 0.62 * fw, 0.7 * fh);
            region.pointer(Pointer::Up, 0.62 * fw, 0.7 * fh);
            let capture_button = region
                .bar()
                .buttons
                .iter()
                .find(|b| b.0 == Button::Capture)
                .unwrap()
                .1;
            region.pointer(
                Pointer::Move,
                (capture_button[0] + capture_button[2]) / 2.,
                (capture_button[1] + capture_button[3]) / 2.,
            );
            shots.push(("picking-region".into(), region.clone(), None));
            let mut window = fresh();
            window.target = Target::Window;
            window.pointer(Pointer::Move, 0.7 * fw, 0.6 * fh);
            assert_eq!(window.hovered_window(), Some(1));
            shots.push(("picking-window".into(), window, None));
            let mut full = fresh();
            full.target = Target::Full;
            shots.push(("picking-full".into(), full, None));
            let mut sliding = Capture::new([fw, fh], scale, 12., areas.clone());
            for _ in 0..6 {
                sliding.advance(1. / 60.);
            }
            shots.push(("picking-sliding".into(), sliding, None));
            let out_take = region.pointer(
                Pointer::Down,
                (capture_button[0] + capture_button[2]) / 2.,
                (capture_button[1] + capture_button[3]) / 2.,
            );
            let taken = frozen.crop(out_take.take.unwrap());
            let mut review = region.clone();
            review.show_review(Shot {
                size: [taken.width, taken.height],
                bytes: Some(412_000),
                note: None,
            });
            while review.advance(1. / 60.) {}
            shots.push(("review".into(), review.clone(), Some(taken.clone())));
            let mut noted = review;
            noted.note("Copied to the clipboard");
            let copy = noted.review().buttons[1].1;
            noted.pointer(Pointer::Move, copy[0] + 4., copy[1] + 4.);
            shots.push(("review-copied".into(), noted, Some(taken)));
            for (name, model, shot) in shots {
                let raw = out.join("frame.bgra");
                renderer
                    .export_capture(
                        (&frozen.pixels, w, h),
                        shot.as_ref()
                            .map(|s| (s.pixels.as_slice(), s.width, s.height)),
                        &model,
                        &raw,
                    )
                    .unwrap();
                let pixels = std::fs::read(&raw).unwrap();
                platform::save_png(
                    &out.join(format!("{name}-{w}x{h}.png")),
                    &platform::Image {
                        pixels,
                        width: w,
                        height: h,
                    },
                )
                .unwrap();
                count += 1;
            }
        }
        let _ = std::fs::remove_file(out.join("frame.bgra"));
        let _ = std::fs::remove_file(out.join("border.bgra"));
        println!("capture_previews={count} synthetic_only=true");
    }
}
