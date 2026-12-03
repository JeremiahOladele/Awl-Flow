//! Awl Capture session on one monitor (AWL_CAPTURE_SCREENSHOTS.md): the
//! frozen screen, the temporary layer, picking, taking, recording with its
//! pill, and the review page's actions. Logs hold outcomes, sizes and
//! durations only.
use awl_core::Rect;
use awl_core::capture::{Button, Capture, Phase, Pointer, Shot, output_size};
use awl_platform::{Overlay, capture as platform, pointer::Kind, recorder};
use awl_render::{CaptureLayer, FrameScene, PillLayer, Renderer};
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

pub struct Session {
    pub monitor: usize,
    pub model: Capture,
    frozen: Option<platform::Image>,
    layer: Option<CaptureLayer>,
    taken: Option<platform::Image>,
    saved: Option<PathBuf>,
    /// The layer needs painting.
    pub dirty: bool,
    pill: Option<PillLayer>,
    pill_dirty: bool,
    recorder: Option<recorder::Recorder>,
    started: Option<Instant>,
    /// The pill rectangle last given to the overlay's region.
    region: Option<Rect>,
}

/// What main does after a session step.
#[derive(Default)]
pub struct Step {
    pub changed: bool,
    pub close: bool,
    /// Start recording this monitor-relative area.
    pub record: Option<[i32; 4]>,
    pub stop: bool,
    /// The quality or microphone changed: save them.
    pub prefs: bool,
}

fn grab_and_layer(
    i: usize,
    overlays: &[Overlay],
    scene: &FrameScene,
    renderer: &Renderer,
) -> Result<(platform::Image, CaptureLayer), String> {
    let o = &overlays[i];
    let own: Vec<_> = overlays.iter().map(|o| o.hwnd).collect();
    let frozen = platform::grab(o.monitor.bounds, &own).map_err(|e| e.to_string())?;
    let layer = renderer
        .open_capture_layer(scene, &frozen.pixels, frozen.width, frozen.height)
        .map_err(|e| e.to_string())?;
    o.lock_full_region(true).map_err(|e| e.to_string())?;
    Ok((frozen, layer))
}

impl Session {
    /// Grab monitor `i` (Awl included), list its windows and put up the layer.
    pub fn open(
        i: usize,
        overlays: &[Overlay],
        scene: &FrameScene,
        renderer: &Renderer,
        border: [f32; 2],
        prefs: (Option<u32>, bool),
    ) -> Result<Self, String> {
        let o = &overlays[i];
        let own: Vec<_> = overlays.iter().map(|o| o.hwnd).collect();
        let (frozen, layer) = grab_and_layer(i, overlays, scene, renderer)?;
        let windows = platform::windows(o.monitor.bounds, &own)
            .into_iter()
            .map(|r| [r.x as f32, r.y as f32, r.right() as f32, r.bottom() as f32])
            .collect();
        let scale = o.dpi as f32 / 96.;
        let mut model = Capture::new(
            [frozen.width as f32, frozen.height as f32],
            scale,
            border[0],
            windows,
        );
        model.left = border[1];
        model.set_prefs(prefs.0, prefs.1);
        Ok(Self {
            monitor: i,
            model,
            frozen: Some(frozen),
            layer: Some(layer),
            taken: None,
            saved: None,
            dirty: true,
            pill: None,
            pill_dirty: false,
            recorder: None,
            started: None,
            region: None,
        })
    }
    pub fn recording(&self) -> bool {
        self.model.phase == Phase::Recording
    }
    /// The recording pill's area (monitor pixels) while recording.
    pub fn pill_area(&self) -> Option<[f32; 4]> {
        self.recording().then(|| self.model.pill_layout().bounds)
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
            record: out.record,
            stop: out.stop,
            prefs: out.prefs,
        };
        if let Some(area) = out.take {
            self.take(area, renderer, log);
            step.changed = true;
        }
        if let (Some(paused), Some(r)) = (out.pause, &self.recorder) {
            r.set_paused(paused);
            let _ = writeln!(log, "capture recording paused={paused}");
        }
        if let Some(action) = out.action {
            self.action(action, overlay, log);
            step.changed = true;
        }
        if self.recording() {
            self.pill_dirty |= step.changed;
        } else {
            self.dirty |= step.changed;
        }
        step
    }
    fn take(&mut self, area: [i32; 4], renderer: &Renderer, log: &mut impl Write) {
        let Some(frozen) = &self.frozen else { return };
        let image = frozen.crop(area);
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
            video: None,
        });
        self.taken = Some(image);
    }
    fn action(&mut self, action: Button, overlay: &Overlay, log: &mut impl Write) {
        let video = self.model.shot.as_ref().is_some_and(|s| s.video.is_some());
        let note = match action {
            Button::Copy if video => match self
                .saved
                .as_ref()
                .map(|p| platform::copy_file(overlay.hwnd, p))
            {
                Some(Ok(())) => "Copied: paste it into a folder, chat or mail",
                _ => "Couldn't copy to the clipboard",
            },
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
                None if video => "Couldn't save: the recording isn't on disk",
                None => "Couldn't save: the screenshot isn't on disk",
            },
            Button::Play => match &self.saved {
                Some(path) if platform::open_file(path) => "Opened in your video player",
                _ => "Couldn't open the video",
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
    /// Start recording `area`: the layer goes, the recorder starts (Awl's
    /// overlays lifted into it) and the pill shows. Main has already
    /// stopped frost snapshots; it installs the region afterwards.
    pub fn start_recording(
        &mut self,
        area: [i32; 4],
        overlays: &[Overlay],
        scene: &FrameScene,
        renderer: &Renderer,
        log: &mut impl Write,
    ) -> Result<(), String> {
        let o = &overlays[self.monitor];
        let size = output_size(
            [(area[2] - area[0]) as u32, (area[3] - area[1]) as u32],
            self.model.quality,
        );
        let folder = recorder::recordings_folder().map_err(|e| e.to_string())?;
        let path = recorder::unique_path(&folder, &platform::local_stamp());
        if let Some(layer) = self.layer.take() {
            renderer.close_capture_layer(layer);
        }
        self.frozen = None;
        let _ = o.lock_full_region(false);
        platform::settle();
        let started = recorder::Recorder::start(recorder::Options {
            monitor: o.monitor.bounds,
            area,
            size,
            microphone: self.model.mic,
            path: path.clone(),
            wake: platform::current_thread(),
            lift: overlays.iter().map(|o| o.hwnd.0 as isize).collect(),
        });
        let rec = match started {
            Ok(r) => r,
            Err(e) => {
                let _ = writeln!(log, "capture record_failed error={e}");
                return Err(e.to_string());
            }
        };
        let _ = writeln!(
            log,
            "capture recording target={:?} width={} height={} quality={} microphone={} sound={}",
            self.model.target,
            size[0],
            size[1],
            self.model.quality,
            self.model.mic,
            rec.has_audio()
        );
        self.model.start_recording();
        let full = awl_core::capture::pill(
            self.model.size[0],
            self.model.scale,
            self.model.left,
            self.model.top,
            true,
        );
        let pill = renderer
            .open_pill_layer(scene, full.bounds)
            .map_err(|e| e.to_string());
        match pill {
            Ok(p) => self.pill = Some(p),
            Err(e) => {
                let _ = writeln!(log, "capture pill_failed error={e}");
            }
        }
        self.pill_dirty = true;
        self.saved = Some(path);
        self.started = Some(Instant::now());
        self.recorder = Some(rec);
        Ok(())
    }
    /// While recording: the pill's time and size, and whether the recorder
    /// failed (then main stops). True when the pill changed.
    pub fn tick(&mut self) -> (bool, bool) {
        let Some(rec) = &self.recorder else {
            return (false, false);
        };
        let clock = self.started.map_or(0., |s| s.elapsed().as_secs_f64());
        let changed = self
            .model
            .set_clock(clock, rec.elapsed().as_secs_f64(), rec.bytes());
        rec.set_ticks(self.model.pill.wants_ticks());
        self.pill_dirty |= changed;
        (changed, rec.error().is_some())
    }
    /// The pill rectangle to add to the window region, when it changed.
    pub fn take_region_change(&mut self) -> Option<Option<Rect>> {
        let now = self.pill_area().map(|b| Rect {
            x: b[0].floor() as i32,
            y: b[1].floor() as i32,
            width: (b[2].ceil() - b[0].floor()) as i32,
            height: (b[3].ceil() - b[1].floor()) as i32,
        });
        (now != self.region).then(|| {
            self.region = now;
            now
        })
    }
    /// Stop recording and show the review page over a fresh frozen screen.
    /// Main restarts frost snapshots afterwards.
    pub fn stop_recording(
        &mut self,
        overlays: &[Overlay],
        scene: &FrameScene,
        renderer: &Renderer,
        log: &mut impl Write,
    ) -> Result<(), String> {
        let Some(rec) = self.recorder.take() else {
            return Ok(());
        };
        let microphone_failed = rec.microphone_failed;
        let finished = rec.stop();
        if let Some(p) = self.pill.take() {
            renderer.close_pill_layer(p);
        }
        let o = &overlays[self.monitor];
        let _ = o.set_extra_region(None);
        self.region = None;
        let _ = writeln!(
            log,
            "capture recorded width={} height={} duration_ms={} bytes={} frames={} sound={} error={}",
            finished.size[0],
            finished.size[1],
            finished.duration_ms,
            finished.bytes,
            finished.frames,
            finished.audio,
            finished.error.is_some()
        );
        let (frozen, mut layer) = grab_and_layer(self.monitor, overlays, scene, renderer)?;
        if let Some(poster) = &finished.poster {
            let _ =
                renderer.set_capture_shot(&mut layer, &poster.pixels, poster.width, poster.height);
        }
        self.frozen = Some(frozen);
        self.layer = Some(layer);
        let note = if finished.error.is_some() {
            Some("Recording stopped: the video couldn't be written".to_string())
        } else if microphone_failed {
            Some("Recorded without sound: the microphone couldn't be opened".to_string())
        } else {
            None
        };
        let on_disk = finished.bytes > 0;
        if !on_disk {
            self.saved = None;
        }
        self.model.show_review(Shot {
            size: finished.size,
            bytes: on_disk.then_some(finished.bytes),
            note,
            video: Some(finished.duration_ms),
        });
        self.dirty = true;
        Ok(())
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        let moving = self.model.active();
        self.model.advance(dt);
        self.dirty |= moving;
        self.model.active()
    }
    /// Keep the layer or pill above a rebuilt scene and paint when needed.
    pub fn draw(
        &mut self,
        renderer: &mut Renderer,
        scene: Option<&FrameScene>,
    ) -> Result<(), String> {
        if let Some(pill) = &mut self.pill {
            if let Some(scene) = scene {
                renderer
                    .keep_pill_on_top(scene, pill)
                    .map_err(|e| e.to_string())?;
            }
            if std::mem::take(&mut self.pill_dirty) {
                renderer
                    .draw_pill(pill, &self.model)
                    .map_err(|e| e.to_string())?;
            }
        }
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
    /// Remove the layer and pill (stopping any recording) and give the
    /// overlay its own region back.
    pub fn close(mut self, renderer: &Renderer, overlay: &Overlay) {
        if let Some(rec) = self.recorder.take() {
            let _ = rec.stop();
        }
        if let Some(p) = self.pill.take() {
            renderer.close_pill_layer(p);
        }
        let _ = overlay.set_extra_region(None);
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
        for (w, h, scale) in [(1600u32, 900u32, 1f32), (1280, 800, 1.25), (800, 600, 1.5)] {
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
                video: None,
            });
            while review.advance(1. / 60.) {}
            shots.push(("review".into(), review.clone(), Some(taken.clone())));
            let mut noted = review;
            noted.note("Copied to the clipboard");
            let copy = noted.review().buttons[1].1;
            noted.pointer(Pointer::Move, copy[0] + 4., copy[1] + 4.);
            shots.push(("review-copied".into(), noted, Some(taken.clone())));
            // Step 2 (R8): Record mode, the quality list, the recording review.
            let mut record = region.clone();
            record.phase = awl_core::capture::Phase::Picking;
            record.mode = awl_core::capture::Mode::Record;
            let rb = record.bar();
            let rbutton = rb.buttons.iter().find(|b| b.0 == Button::Record).unwrap().1;
            record.pointer(
                Pointer::Move,
                (rbutton[0] + rbutton[2]) / 2.,
                (rbutton[1] + rbutton[3]) / 2.,
            );
            let tier = if rb.rows == 2 {
                "two-rows"
            } else if rb.labels {
                "labels"
            } else {
                "icons"
            };
            shots.push((format!("record-bar-{tier}"), record.clone(), None));
            let mut listed = record.clone();
            listed.menu_open = true;
            listed.mic = false;
            let item = listed.menu().unwrap().items[1].1;
            listed.pointer(Pointer::Move, item[0] + 4., item[1] + 4.);
            shots.push(("record-quality-list".into(), listed, None));
            let mut recorded = region.clone();
            recorded.show_review(Shot {
                size: [1280, 720],
                bytes: Some(12 * 1_048_576),
                note: None,
                video: Some(42_400),
            });
            while recorded.advance(1. / 60.) {}
            shots.push(("record-review".into(), recorded, Some(taken)));
            // The pill over the plain backdrop: starting, collapsed, expanded, paused.
            let mut pill = fresh();
            pill.left = c
                .frame
                .border_left_thickness
                .unwrap_or(c.frame.border_thickness) as f32;
            pill.top = c
                .frame
                .border_top_thickness
                .unwrap_or(c.frame.border_thickness) as f32;
            pill.mode = awl_core::capture::Mode::Record;
            pill.start_recording();
            pill.set_clock(1., 1., 312_000);
            let mut pills = vec![("pill-starting", pill.clone())];
            pill.set_clock(4., 4., 1_250_000);
            pills.push(("pill-collapsed", pill.clone()));
            let b = pill.pill_layout().bounds;
            pill.pointer(Pointer::Down, (b[0] + b[2]) / 2., (b[1] + b[3]) / 2.);
            pill.set_clock(65., 64., 23_400_000);
            let stop = pill.pill_layout().buttons[1].1;
            pill.pointer(Pointer::Move, stop[0] + 4., stop[1] + 4.);
            pills.push(("pill-expanded", pill.clone()));
            let pause = pill.pill_layout().buttons[0].1;
            pill.pointer(Pointer::Down, pause[0] + 4., pause[1] + 4.);
            pills.push(("pill-paused", pill));
            for (name, model) in pills {
                let raw = out.join("frame.bgra");
                renderer
                    .export_pill((&frozen.pixels, w, h), &model, &raw)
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
