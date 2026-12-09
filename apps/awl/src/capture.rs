//! Awl Capture session on one monitor (AWL_CAPTURE_SCREENSHOTS.md,
//! AWL_CAPTURE_ATTACHED.md): the frozen screen and picking layer, taking,
//! recording, the review page's actions and its player. The bar, the report
//! and the review page are the border's capture section (main places it in
//! the field; the renderer draws `model.view()`). Logs hold outcomes, sizes
//! and durations only.
use awl_core::Rect;
use awl_core::capture::{Button, Capture, Phase, Pointer, Shot, output_size};
use awl_core::tools::ToolKind;
use awl_platform::{Overlay, capture as platform, pointer::Kind, recorder};
use awl_render::{CaptureLayer, FrameScene, Renderer, VideoLayer};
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
    /// The picking layer needs painting.
    pub dirty: bool,
    recorder: Option<recorder::Recorder>,
    started: Option<Instant>,
    /// The section box last added to the overlay's region.
    region: Option<Rect>,
    /// The review page's player (a recording).
    video: Option<VideoLayer>,
    /// Open the player at the next draw (it needs the scene).
    video_pending: bool,
    /// The window that had the foreground before capture took it to free a
    /// game's cursor (AWL_110); handed back when recording starts or on close.
    previous_foreground: Option<usize>,
    /// The status window shows the recording time (AWL_133.md): keep the
    /// recorder's once-a-second ticks on while it is open.
    pub status_ticks: bool,
    /// AWL_147: the review sent its file to a tool (main opens it).
    send: Option<(ToolKind, PathBuf)>,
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
    /// The picking layer went away (the desktop is live again).
    pub unlocked: bool,
    /// AWL_147: open this tool with this file (main closes the review).
    pub send: Option<(ToolKind, PathBuf)>,
}

impl Session {
    /// Grab monitor `i` (Awl included), list its windows and put up the
    /// picking layer under the border. `border` is [top, left, right, bottom]
    /// in DIP.
    pub fn open(
        i: usize,
        overlays: &[Overlay],
        scene: &FrameScene,
        renderer: &Renderer,
        border: [f32; 4],
        prefs: (Option<u32>, bool),
    ) -> Result<Self, String> {
        let o = &overlays[i];
        let own: Vec<_> = overlays.iter().map(|o| o.hwnd).collect();
        let frozen = platform::grab(o.monitor.bounds, &own).map_err(|e| e.to_string())?;
        let layer = renderer
            .open_capture_layer(scene, &frozen.pixels, frozen.width, frozen.height)
            .map_err(|e| e.to_string())?;
        if let Err(e) = o.lock_full_region(true) {
            renderer.close_capture_layer(layer);
            return Err(e.to_string());
        }
        let previous_foreground = platform::free_cursor(o.hwnd);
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
        model.right = border[2];
        model.bottom = border[3];
        model.set_prefs(prefs.0, prefs.1);
        Ok(Self {
            monitor: i,
            model,
            frozen: Some(frozen),
            layer: Some(layer),
            taken: None,
            saved: None,
            dirty: true,
            recorder: None,
            started: None,
            region: None,
            video: None,
            video_pending: false,
            previous_foreground,
            status_ticks: false,
            send: None,
        })
    }
    pub fn recording(&self) -> bool {
        self.model.phase == Phase::Recording
    }
    /// The whole monitor is Awl Capture's (picking over the frozen screen).
    pub fn picking(&self) -> bool {
        self.model.phase == Phase::Picking
    }
    /// A recording plays in the review page (main keeps ticking).
    pub fn playing(&self) -> bool {
        self.video.is_some() && self.model.play.is_some_and(|p| p.playing)
    }
    pub fn pointer(
        &mut self,
        kind: Kind,
        x: f32,
        y: f32,
        overlay: &Overlay,
        renderer: &mut Renderer,
        log: &mut impl Write,
    ) -> Step {
        let kind = match kind {
            Kind::Down => Pointer::Down,
            Kind::Up => Pointer::Up,
            Kind::Cancel => Pointer::Cancel,
            Kind::Leave => Pointer::Leave,
            Kind::Move | Kind::Hover => Pointer::Move,
        };
        if self.picking() {
            // A game may clip the cursor again: picking needs the whole screen.
            platform::unclip_cursor();
        }
        let out = self.model.pointer(kind, x, y);
        let mut step = Step {
            changed: out.changed,
            close: out.close,
            record: out.record,
            stop: out.stop,
            prefs: out.prefs,
            unlocked: false,
            send: None,
        };
        if let Some(area) = out.take {
            step.unlocked = self.take(area, overlay, renderer, log);
            step.changed = true;
        }
        if let (Some(paused), Some(r)) = (out.pause, &self.recorder) {
            r.set_paused(paused);
            let _ = writeln!(log, "capture recording paused={paused}");
        }
        if let Some(video) = &mut self.video {
            if let Some(play) = out.play {
                let result = if play { video.play() } else { video.pause() };
                let _ = writeln!(log, "capture video play={play} ok={}", result.is_ok());
            }
            if let Some(t) = out.seek {
                let _ = video.seek(t);
            }
        }
        if let Some(action) = out.action {
            self.action(action, overlay, log);
            step.changed = true;
            step.send = self.send.take();
        }
        self.dirty |= step.changed && self.picking();
        step
    }
    /// Take `area` of the frozen screen: save it, close the picking layer
    /// (the desktop is live) and show the review page. True when the layer
    /// went away.
    fn take(
        &mut self,
        area: [i32; 4],
        overlay: &Overlay,
        renderer: &mut Renderer,
        log: &mut impl Write,
    ) -> bool {
        let Some(frozen) = &self.frozen else {
            return false;
        };
        let image = frozen.crop(area);
        if image.width == 0 || image.height == 0 {
            return false;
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
        let _ = renderer.set_capture_image(Some((&image.pixels, image.width, image.height)));
        self.model.show_review(Shot {
            size: [image.width, image.height],
            bytes,
            note: None,
            video: None,
        });
        self.taken = Some(image);
        self.unlock(overlay, renderer);
        true
    }
    /// Close the picking layer and give the overlay its own region back.
    fn unlock(&mut self, overlay: &Overlay, renderer: &Renderer) {
        if let Some(layer) = self.layer.take() {
            renderer.close_capture_layer(layer);
        }
        self.frozen = None;
        let _ = overlay.lock_full_region(false);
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
            Button::Compressor | Button::Converter => {
                match send_to(action, self.saved.as_deref(), video) {
                    Ok(send) => {
                        let note = match send.0 {
                            ToolKind::Compressor => "Opening in the Compressor…",
                            ToolKind::Converter => "Opening in the Converter…",
                        };
                        self.send = Some(send);
                        note
                    }
                    Err(note) => note,
                }
            }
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
    }
    /// Start recording `area`: the picking layer goes, the recorder starts
    /// (Awl's overlays lifted into it) and the report hangs from the border.
    /// Main has already stopped frost snapshots.
    pub fn start_recording(
        &mut self,
        area: [i32; 4],
        overlays: &[Overlay],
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
        self.unlock(o, renderer);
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
        // Recording a game: it gets its input (and cursor) back.
        self.give_back_foreground(o);
        self.saved = Some(path);
        self.started = Some(Instant::now());
        self.recorder = Some(rec);
        Ok(())
    }
    /// While recording: the report's time and size, and whether the
    /// recorder failed (then main stops). While a recording plays: its
    /// position. True when the drawn section changed.
    pub fn tick(&mut self) -> (bool, bool) {
        if let Some(video) = &self.video {
            let v = video.state();
            let changed = self.model.set_playback(v.playing, v.position, v.duration);
            return (changed, false);
        }
        let Some(rec) = &self.recorder else {
            return (false, false);
        };
        let clock = self.started.map_or(0., |s| s.elapsed().as_secs_f64());
        let changed = self
            .model
            .set_clock(clock, rec.elapsed().as_secs_f64(), rec.bytes());
        rec.set_ticks(self.model.pill.wants_ticks() || self.status_ticks);
        (changed, rec.error().is_some())
    }
    /// The section's visible box (pixels) to add to the overlay's region
    /// while the desktop is live, when it changed.
    pub fn take_region_change(&mut self) -> Option<Option<Rect>> {
        let now = (!self.picking()).then(|| {
            let r = self.model.section();
            let s = f64::from(self.model.scale);
            let (x0, x1, y1) = (r[0] * s, r[2] * s, r[3] * s);
            Rect {
                x: x0.floor() as i32,
                y: 0,
                width: (x1.ceil() - x0.floor()) as i32,
                height: y1.ceil().max(1.) as i32,
            }
        });
        (now != self.region).then(|| {
            self.region = now;
            now
        })
    }
    /// The status window's pause button (AWL_133.md): what the pill's pause
    /// button does.
    pub fn toggle_pause(&mut self, log: &mut impl Write) {
        let Some(r) = &self.recorder else {
            return;
        };
        self.model.pill.paused = !self.model.pill.paused;
        r.set_paused(self.model.pill.paused);
        let _ = writeln!(
            log,
            "capture recording paused={} from=status",
            self.model.pill.paused
        );
    }
    /// Stop recording and show the review page with its player.
    pub fn stop_recording(&mut self, renderer: &mut Renderer, log: &mut impl Write) {
        let Some(rec) = self.recorder.take() else {
            return;
        };
        let microphone_failed = rec.microphone_failed;
        let finished = rec.stop();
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
        let _ = renderer.set_capture_image(
            finished
                .poster
                .as_ref()
                .map(|p| (p.pixels.as_slice(), p.width, p.height)),
        );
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
        self.video_pending = on_disk && finished.error.is_none();
        self.model.show_review(Shot {
            size: finished.size,
            bytes: on_disk.then_some(finished.bytes),
            note,
            video: Some(finished.duration_ms),
        });
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        let moving = self.model.active();
        self.model.advance(dt);
        self.dirty |= moving && self.picking();
        self.model.active()
    }
    /// Keep the picking layer under a rebuilt scene and paint it when
    /// needed; open, place and feed the player.
    pub fn draw(
        &mut self,
        renderer: &mut Renderer,
        scene: Option<&FrameScene>,
        log: &mut impl Write,
    ) -> Result<(), String> {
        if let Some(layer) = &mut self.layer {
            if let Some(scene) = scene {
                renderer
                    .keep_capture_layer(scene, layer)
                    .map_err(|e| e.to_string())?;
            }
            if std::mem::take(&mut self.dirty) {
                renderer
                    .draw_capture_layer(layer, &self.model)
                    .map_err(|e| e.to_string())?;
            }
        }
        if std::mem::take(&mut self.video_pending)
            && let Some(path) = &self.saved
        {
            let thread = platform::current_thread();
            match renderer.open_video(
                path,
                false,
                Box::new(move || awl_platform::wallpaper::wake(thread)),
            ) {
                Ok(v) => self.video = Some(v),
                Err(e) => {
                    let _ = writeln!(log, "capture video_failed error={e}");
                    self.model.play = None;
                    self.model.note("This recording can't play here");
                }
            }
        }
        if let Some(video) = &mut self.video {
            if let Some(scene) = scene {
                renderer
                    .keep_video(scene, video)
                    .map_err(|e| e.to_string())?;
            }
            let r = self.model.review();
            renderer
                .place_video(video, r.image, 0.)
                .map_err(|e| e.to_string())?;
            renderer.video_tick(video).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    /// Remove the layer and player (stopping any recording) and give the
    /// overlay its own region back.
    /// Give the foreground back (recording a game: the game needs its input).
    pub fn give_back_foreground(&mut self, overlay: &Overlay) {
        platform::give_back_foreground(overlay.hwnd, self.previous_foreground.take());
    }
    pub fn close(mut self, renderer: &mut Renderer, overlay: &Overlay) {
        self.give_back_foreground(overlay);
        if let Some(rec) = self.recorder.take() {
            let _ = rec.stop();
        }
        if let Some(v) = self.video.take() {
            renderer.close_video(v);
        }
        let _ = overlay.set_extra_region(None);
        if let Some(layer) = self.layer.take() {
            renderer.close_capture_layer(layer);
        }
        let _ = overlay.lock_full_region(false);
        renderer.capture = None;
        let _ = renderer.set_capture_image(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use awl_config::Config;
    use awl_core::{BorderField, FrameGeometry, Rect, capture::Mode, capture::Target, performance};

    /// A dark gradient with two grey "windows" (generated pixels only).
    fn backdrop(w: u32, h: u32, windows: &[[f32; 4]]) -> Vec<u8> {
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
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
        pixels
    }

    fn centre(r: [f32; 4]) -> (f32, f32) {
        ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.)
    }

    /// One preview: what the overlay shows for `model`.
    struct Shot {
        name: String,
        model: Option<Capture>,
        image: Option<platform::Image>,
        /// The topdash's depth (DIP).
        topdash: f64,
        /// Render the topdash as an untouched section (the bump before the fix).
        before_fix: bool,
    }

    /// AWL_CAPTURE_ATTACHED.md A8: the border field with Awl Capture's
    /// section from the production shader, its contents drawn into the
    /// strips, over a synthetic desktop (live) or the picking layer.
    #[test]
    #[ignore = "native synthetic: attached capture previews; generated pixels only"]
    fn capture_layer_review_exports() {
        let _apartment = awl_platform::Apartment::new().unwrap();
        let c = Config::load(None).unwrap();
        let mut renderer = Renderer::new().unwrap();
        assert!(renderer.gpu_active());
        let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/capture-previews");
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        let top = c
            .frame
            .border_top_thickness
            .unwrap_or(c.frame.border_thickness) as f32;
        let left = c
            .frame
            .border_left_thickness
            .unwrap_or(c.frame.border_thickness) as f32;
        let right = c
            .frame
            .border_right_thickness
            .unwrap_or(c.frame.border_thickness) as f32;
        let bottom = c
            .frame
            .border_bottom_thickness
            .unwrap_or(c.frame.border_thickness) as f32;
        let merge = c.frame.merge_blend_radius;
        let mut count = 0;
        for (w, h, scale) in [(1600u32, 900u32, 1f32), (1280, 800, 1.25), (800, 600, 1.5)] {
            let (fw, fh) = (w as f32, h as f32);
            let windows = [
                [0.08 * fw, 0.12 * fh, 0.45 * fw, 0.6 * fh],
                [0.4 * fw, 0.25 * fh, 0.9 * fw, 0.85 * fh],
            ];
            let desktop = backdrop(w, h, &windows);
            let frozen = platform::Image {
                pixels: desktop.clone(),
                width: w,
                height: h,
            };
            let (wd, hd) = (
                f64::from(w) / f64::from(scale),
                f64::from(h) / f64::from(scale),
            );
            let open_depth = performance::depth(hd);
            let fresh = || {
                let mut m = Capture::new([fw, fh], scale, top, windows.to_vec());
                m.left = left;
                m.right = right;
                m.bottom = bottom;
                while m.advance(1. / 60.) {}
                m
            };
            let shot = |name: &str, model: Option<Capture>, image: Option<platform::Image>| Shot {
                name: name.into(),
                model,
                image,
                topdash: 0.,
                before_fix: false,
            };
            let mut shots = Vec::new();
            // The closed topdash: before the fix (bump) and after.
            shots.push(Shot {
                before_fix: true,
                ..shot("topdash-closed-before-fix", None, None)
            });
            shots.push(shot("topdash-closed-after-fix", None, None));
            // Picking: region selected, Screenshot hovered.
            let mut region = fresh();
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
            let (cx, cy) = centre(capture_button);
            region.pointer(Pointer::Move, cx, cy);
            let b = region.bar();
            let tier = match (b.labels, b.rows) {
                (true, _) => "labels".to_string(),
                (false, 1) => "icons".to_string(),
                (false, n) => format!("{n}-rows"),
            };
            shots.push(shot(
                &format!("picking-region-{tier}"),
                Some(region.clone()),
                None,
            ));
            let mut window = fresh();
            window.target = Target::Window;
            window.pointer(Pointer::Move, 0.7 * fw, 0.6 * fh);
            assert_eq!(window.hovered_window(), Some(1));
            shots.push(shot("picking-window", Some(window), None));
            let mut sliding = Capture::new([fw, fh], scale, top, windows.to_vec());
            sliding.left = left;
            sliding.right = right;
            sliding.bottom = bottom;
            for _ in 0..6 {
                sliding.advance(1. / 60.);
            }
            shots.push(shot("picking-sliding", Some(sliding), None));
            // Record mode and its quality list.
            let mut record = region.clone();
            record.mode = Mode::Record;
            let rbutton = record
                .bar()
                .buttons
                .iter()
                .find(|b| b.0 == Button::Record)
                .unwrap()
                .1;
            let (rx, ry) = centre(rbutton);
            record.pointer(Pointer::Move, rx, ry);
            shots.push(shot("record-bar", Some(record.clone()), None));
            let mut listed = record.clone();
            listed.menu_open = true;
            listed.mic = false;
            let item = listed.menu().unwrap().items[1].1;
            listed.pointer(Pointer::Move, item[0] + 4., item[1] + 4.);
            shots.push(shot("record-quality-list", Some(listed), None));
            // Screenshot review (desktop live).
            let take = region.pointer(Pointer::Down, cx, cy);
            let taken = frozen.crop(take.take.unwrap());
            let mut review = region.clone();
            review.show_review(awl_core::capture::Shot {
                size: [taken.width, taken.height],
                bytes: Some(412_000),
                note: None,
                video: None,
            });
            while review.advance(1. / 60.) {}
            shots.push(shot(
                "review-screenshot",
                Some(review.clone()),
                Some(taken.clone()),
            ));
            let mut ridden = review.clone();
            ridden.set_ride(open_depth as f32);
            shots.push(Shot {
                topdash: open_depth,
                ..shot(
                    "review-riding-open-topdash",
                    Some(ridden),
                    Some(taken.clone()),
                )
            });
            // Recording review (paused at 0:12 of 0:42).
            let mut recorded = region.clone();
            recorded.show_review(awl_core::capture::Shot {
                size: [1280, 720],
                bytes: Some(12 * 1_048_576),
                note: None,
                video: Some(42_400),
            });
            while recorded.advance(1. / 60.) {}
            recorded.set_playback(false, 12., 42.4);
            shots.push(shot(
                "review-video-paused",
                Some(recorded),
                Some(taken.clone()),
            ));
            // The report at the top right: collapsed, expanded.
            let mut pill = fresh();
            pill.mode = Mode::Record;
            pill.start_recording();
            pill.set_clock(4., 4., 1_250_000);
            while pill.advance(1. / 60.) {}
            shots.push(shot("pill-collapsed", Some(pill.clone()), None));
            let (px, py) = centre(pill.pill_layout().bounds);
            // 0.6.0: a click is a press and a release (AWL_RUNNER.md G2).
            let mut dragged = pill.clone();
            pill.pointer(Pointer::Down, px, py);
            pill.pointer(Pointer::Up, px, py);
            pill.set_clock(65., 64., 23_400_000);
            while pill.advance(1. / 60.) {}
            let stop = pill.pill_layout().buttons[1].1;
            pill.pointer(Pointer::Move, stop[0] + 4., stop[1] + 4.);
            shots.push(shot("pill-expanded", Some(pill), None));
            // Dragged away from the corner, still held.
            dragged.pointer(Pointer::Down, px, py);
            dragged.pointer(
                Pointer::Move,
                px - (wd * 0.3) as f32,
                py + (hd * 0.25) as f32,
            );
            while dragged.advance(1. / 60.) {}
            shots.push(shot("pill-dragged", Some(dragged), None));

            let bounds = Rect {
                x: 0,
                y: 0,
                width: w as i32,
                height: h as i32,
            };
            let dpi = (96. * scale) as u32;
            for s in shots {
                let mut sections = Vec::new();
                performance::reserve(&mut sections, wd, hd);
                if s.before_fix {
                    sections[0].id = "before-fix".into();
                }
                awl_core::capture::reserve(&mut sections);
                let mut field = BorderField::new(wd, hd, c.border_spec(wd, hd).unwrap())
                    .unwrap()
                    .with_sections(sections, merge)
                    .unwrap()
                    .with_section_depths(&[0., s.topdash])
                    .unwrap();
                let picking = s.model.as_ref().is_some_and(|m| m.phase == Phase::Picking);
                if let Some(m) = &s.model {
                    let r = m.section();
                    field = field
                        .with_free_section(
                            0,
                            [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.],
                            [r[2] - r[0], r[3] - r[1]],
                        )
                        .unwrap();
                }
                let field = field.with_straight_edge_guard();
                renderer.capture = s.model.as_ref().map(Capture::view);
                renderer
                    .set_capture_image(
                        s.image
                            .as_ref()
                            .map(|i| (i.pixels.as_slice(), i.width, i.height)),
                    )
                    .unwrap();
                let frame = FrameGeometry::from_field(bounds, dpi, &field).unwrap();
                let snapshot = field.shader_snapshot(bounds, dpi).unwrap();
                let raw = out.join("border.bgra");
                renderer
                    .export_shader_frame(&frame, &snapshot, [0.03, 0.03, 0.035, 1.], &raw)
                    .unwrap();
                let over = std::fs::read(&raw).unwrap();
                // Under the strips: the picking layer, or the live desktop.
                let mut pixels = match (&s.model, picking) {
                    (Some(m), true) => {
                        let layer = out.join("layer.bgra");
                        renderer
                            .export_capture_layer((&frozen.pixels, w, h), m, &layer)
                            .unwrap();
                        std::fs::read(&layer).unwrap()
                    }
                    _ => desktop.clone(),
                };
                for (d, o) in pixels.chunks_exact_mut(4).zip(over.chunks_exact(4)) {
                    let a = f32::from(o[3]) / 255.;
                    for k in 0..3 {
                        d[k] = (f32::from(o[k]) + f32::from(d[k]) * (1. - a)).round() as u8;
                    }
                    d[3] = 255;
                }
                platform::save_png(
                    &out.join(format!("{}-{w}x{h}.png", s.name)),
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
        renderer.capture = None;
        let _ = renderer.set_capture_image(None);
        let _ = std::fs::remove_file(out.join("border.bgra"));
        let _ = std::fs::remove_file(out.join("layer.bgra"));
        println!("capture_previews={count} synthetic_only=true");
    }

    /// AWL_CAPTURE_ATTACHED.md A7: the in-panel player on a generated MP4
    /// (temporary folder, muted, no device settings touched).
    #[test]
    #[ignore = "native: Media Foundation player on a generated MP4; muted"]
    fn a7_player_plays_pauses_seeks_and_ends() {
        use std::time::{Duration, Instant};
        let _apartment = awl_platform::Apartment::new().unwrap();
        let dir = std::env::temp_dir().join(format!("awl-a7-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a7.mp4");
        let (w, h) = (320u32, 240u32);
        let (fps, frames) = (30i64, 90i64);
        let length = frames as f64 / fps as f64;
        {
            let writer = recorder::Mp4Writer::create(&path, [w, h], None).unwrap();
            let mut bgra = vec![0u8; (w * h * 4) as usize];
            for y in 0..h as usize {
                let v = if y < h as usize / 2 { 200 } else { 40 };
                for x in 0..w as usize {
                    let p = (y * w as usize + x) * 4;
                    bgra[p..p + 4].copy_from_slice(&[v, v, v, 255]);
                }
            }
            let mut scratch = Vec::new();
            for f in 0..frames {
                let nv12 = awl_core::capture::nv12(&bgra, w, h, w as usize * 4, w, h, &mut scratch);
                writer.video(&nv12, f * 10_000_000 / fps).unwrap();
            }
            writer.finish().unwrap();
        }
        let renderer = Renderer::new().unwrap();
        let mut video = renderer.open_video(&path, true, Box::new(|| {})).unwrap();
        // As the app's loop: each step shows the player's next frame.
        let wait =
            |video: &mut VideoLayer, until: &dyn Fn(&awl_render::VideoState) -> bool, secs: f64| {
                let start = Instant::now();
                loop {
                    let _ = renderer.video_tick(video);
                    let s = video.state();
                    if until(&s) || start.elapsed().as_secs_f64() > secs {
                        return s;
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
            };
        let s = wait(&mut video, &|s| s.ready || s.error, 5.);
        assert!(s.ready && !s.error, "A7 open: {s:?}");
        println!("A7 duration={:.3} written={length:.3}", s.duration);
        assert!(
            (s.duration - length).abs() <= 0.1,
            "A7 duration {}",
            s.duration
        );
        // The first frame: top half 200, bottom half 40 (within 12).
        renderer
            .place_video(&mut video, [0., 0., w as f32, h as f32], 0.)
            .unwrap();
        let start = Instant::now();
        while !renderer.video_tick(&mut video).unwrap() && start.elapsed().as_secs() < 3 {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(video.shown(), "A7: no first frame");
        let frame = video.read_frame([w, h]).unwrap();
        let grey = |y: u32| frame[((y * w + w / 2) * 4) as usize];
        let (upper, lower) = (grey(h / 4), grey(3 * h / 4));
        println!("A7 frame greys upper={upper} lower={lower}");
        assert!(upper.abs_diff(200) <= 12 && lower.abs_diff(40) <= 12);
        // Play: the position advances.
        video.play().unwrap();
        let s = wait(&mut video, &|s| s.position >= 0.5, 3.);
        println!("A7 playing position={:.3}", s.position);
        assert!(s.position >= 0.5 && s.playing, "A7 play: {s:?}");
        // Pause: the position holds.
        video.pause().unwrap();
        std::thread::sleep(Duration::from_millis(100));
        let held = video.state().position;
        std::thread::sleep(Duration::from_millis(500));
        let s = video.state();
        println!("A7 paused {held:.3} -> {:.3}", s.position);
        assert!(
            !s.playing && (s.position - held).abs() <= 0.1,
            "A7 pause: {s:?}"
        );
        // Seek to the middle.
        video.seek(length / 2.).unwrap();
        let s = wait(&mut video, &|s| (s.position - length / 2.).abs() <= 0.5, 3.);
        println!(
            "A7 seek target={:.3} position={:.3}",
            length / 2.,
            s.position
        );
        assert!((s.position - length / 2.).abs() <= 0.5, "A7 seek: {s:?}");
        // Play to the end: ended, stopped.
        video.play().unwrap();
        let s = wait(&mut video, &|s| s.ended, length + 3.);
        println!(
            "A7 ended={} playing={} position={:.3}",
            s.ended, s.playing, s.position
        );
        assert!(s.ended && !s.playing, "A7 end: {s:?}");
        let before = video.frames;
        while renderer.video_tick(&mut video).unwrap() {}
        let settled = video.frames;
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            !renderer.video_tick(&mut video).unwrap(),
            "A7: frames after the end"
        );
        println!("A7 frames={before}..{settled}");
        // Shutdown: nothing more (the layer and engine are gone).
        renderer.close_video(video);
        let _ = std::fs::remove_dir_all(&dir);
        println!("A7 shutdown ok");
    }
}

/// AWL_147: where the review's Compressor or Converter button sends the
/// shot, or the note to show instead. The Converter takes pictures only.
pub fn send_to(
    action: Button,
    saved: Option<&std::path::Path>,
    video: bool,
) -> Result<(ToolKind, PathBuf), &'static str> {
    let kind = match action {
        Button::Compressor => ToolKind::Compressor,
        Button::Converter => ToolKind::Converter,
        _ => return Err(""),
    };
    match saved {
        Some(_) if video && kind == ToolKind::Converter => {
            Err("The Converter takes pictures; send recordings to the Compressor")
        }
        Some(path) => Ok((kind, path.to_path_buf())),
        None if video => Err("Couldn't send: the recording isn't on disk"),
        None => Err("Couldn't send: the screenshot isn't on disk"),
    }
}

#[cfg(test)]
mod send_tests {
    use super::*;
    /// AWL_147 C1: the review sends a saved shot to the right tool; a
    /// recording can't go to the Converter; no file means a note.
    #[test]
    fn c1_review_sends_to_tools() {
        let shot = std::path::Path::new(r"C:\Shots\a.png");
        assert_eq!(
            send_to(Button::Compressor, Some(shot), false),
            Ok((ToolKind::Compressor, shot.to_path_buf()))
        );
        assert_eq!(
            send_to(Button::Converter, Some(shot), false),
            Ok((ToolKind::Converter, shot.to_path_buf()))
        );
        let clip = std::path::Path::new(r"C:\Videos\a.mp4");
        assert_eq!(
            send_to(Button::Compressor, Some(clip), true),
            Ok((ToolKind::Compressor, clip.to_path_buf()))
        );
        assert!(send_to(Button::Converter, Some(clip), true).unwrap_err().contains("Compressor"));
        assert!(send_to(Button::Converter, None, false).unwrap_err().contains("isn't on disk"));
        assert!(send_to(Button::Compressor, None, true).unwrap_err().contains("recording"));
        assert!(send_to(Button::Copy, Some(shot), false).is_err());
    }
}
