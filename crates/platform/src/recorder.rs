//! Awl Capture recording (AWL_CAPTURE_SCREENSHOTS.md, step 2): Windows
//! Graphics Capture of one monitor area, frames converted to NV12 and written
//! as H.264 into an MP4 by the Media Foundation sink writer, with AAC sound
//! from the default microphone (WASAPI) when asked. Frames are written only
//! when the screen changes, at most 30 a second. Nothing here logs pixels,
//! sound, file names or paths.
use crate::capture::Image;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use windows::{
    Foundation::TypedEventHandler,
    Graphics::{
        Capture::*,
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
    },
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            Dwm::DwmFlush,
            Dxgi::{Common::*, IDXGIDevice},
            Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint},
        },
        Media::{Audio::*, MediaFoundation::*},
        System::{
            Com::*,
            Threading::{CreateEventW, WaitForSingleObject},
            WinRT::{Direct3D11::*, Graphics::Capture::IGraphicsCaptureItemInterop},
        },
        UI::WindowsAndMessaging::{GetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE},
    },
    core::*,
};

/// Frames a second at most.
pub const FPS: i64 = 30;
const FRAME: i64 = 10_000_000 / FPS;

/// Recording threads now running (R7: stopping ends every one).
static THREADS: AtomicUsize = AtomicUsize::new(0);
pub fn threads_running() -> usize {
    THREADS.load(Ordering::SeqCst)
}
struct Counted;
impl Counted {
    fn new() -> Self {
        THREADS.fetch_add(1, Ordering::SeqCst);
        Counted
    }
}
impl Drop for Counted {
    fn drop(&mut self) {
        THREADS.fetch_sub(1, Ordering::SeqCst);
    }
}

fn fail(e: impl std::fmt::Display) -> Error {
    Error::new(E_FAIL, e.to_string())
}

/// Sound written to the MP4: 16-bit PCM in, AAC out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioFormat {
    pub rate: u32,
    pub channels: u16,
}

/// Media Foundation's MP4 sink writer with one H.264 stream (NV12 in) and
/// an optional AAC stream (16-bit PCM in).
pub struct Mp4Writer {
    writer: IMFSinkWriter,
    video: u32,
    audio: Option<(u32, AudioFormat)>,
    size: [u32; 2],
}
// The sink writer is free-threaded; Awl serialises calls behind a Mutex.
unsafe impl Send for Mp4Writer {}

fn pack(a: u32, b: u32) -> u64 {
    (u64::from(a) << 32) | u64::from(b)
}
impl Mp4Writer {
    pub fn create(path: &Path, size: [u32; 2], audio: Option<AudioFormat>) -> Result<Self> {
        unsafe {
            MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
            let result = (|| {
                let mut attrs = None;
                MFCreateAttributes(&mut attrs, 2)?;
                let attrs = attrs.ok_or_else(|| fail("no attributes"))?;
                attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
                let wide: Vec<u16> = path
                    .as_os_str()
                    .to_string_lossy()
                    .encode_utf16()
                    .chain(Some(0))
                    .collect();
                let writer = MFCreateSinkWriterFromURL(PCWSTR(wide.as_ptr()), None, &attrs)?;
                let [w, h] = size;
                let video_type = |subtype: &GUID, encoded: bool| -> Result<IMFMediaType> {
                    let t = MFCreateMediaType()?;
                    t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                    t.SetGUID(&MF_MT_SUBTYPE, subtype)?;
                    t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                    t.SetUINT64(&MF_MT_FRAME_SIZE, pack(w, h))?;
                    t.SetUINT64(&MF_MT_FRAME_RATE, pack(FPS as u32, 1))?;
                    t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
                    t.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
                    t.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
                    if encoded {
                        t.SetUINT32(&MF_MT_AVG_BITRATE, bitrate(size))?;
                    } else {
                        t.SetUINT32(&MF_MT_DEFAULT_STRIDE, w)?;
                    }
                    Ok(t)
                };
                let video = writer.AddStream(&video_type(&MFVideoFormat_H264, true)?)?;
                writer.SetInputMediaType(video, &video_type(&MFVideoFormat_NV12, false)?, None)?;
                let audio = match audio {
                    None => None,
                    Some(f) => {
                        let audio_type = |subtype: &GUID| -> Result<IMFMediaType> {
                            let t = MFCreateMediaType()?;
                            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                            t.SetGUID(&MF_MT_SUBTYPE, subtype)?;
                            t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                            t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, f.rate)?;
                            t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, u32::from(f.channels))?;
                            Ok(t)
                        };
                        let out = audio_type(&MFAudioFormat_AAC)?;
                        // 128 kbit/s.
                        out.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 16_000)?;
                        let stream = writer.AddStream(&out)?;
                        let input = audio_type(&MFAudioFormat_PCM)?;
                        let align = u32::from(f.channels) * 2;
                        input.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, align)?;
                        input.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, f.rate * align)?;
                        writer.SetInputMediaType(stream, &input, None)?;
                        Some((stream, f))
                    }
                };
                writer.BeginWriting()?;
                Ok(Self {
                    writer,
                    video,
                    audio,
                    size,
                })
            })();
            if result.is_err() {
                let _ = MFShutdown();
            }
            result
        }
    }
    pub fn size(&self) -> [u32; 2] {
        self.size
    }
    fn write(&self, stream: u32, bytes: &[u8], time: i64, duration: i64) -> Result<()> {
        unsafe {
            let buffer = MFCreateMemoryBuffer(bytes.len() as u32)?;
            let mut data = std::ptr::null_mut();
            buffer.Lock(&mut data, None, None)?;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), data, bytes.len());
            buffer.Unlock()?;
            buffer.SetCurrentLength(bytes.len() as u32)?;
            let sample = MFCreateSample()?;
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(time)?;
            sample.SetSampleDuration(duration)?;
            self.writer.WriteSample(stream, &sample)
        }
    }
    /// One NV12 frame at `time` (100 ns units from the start).
    pub fn video(&self, nv12: &[u8], time: i64) -> Result<()> {
        self.write(self.video, nv12, time, FRAME)
    }
    /// Interleaved 16-bit samples starting at `time`.
    pub fn audio(&self, pcm: &[i16], time: i64) -> Result<()> {
        let Some((stream, f)) = self.audio else {
            return Ok(());
        };
        if pcm.is_empty() {
            return Ok(());
        }
        let frames = pcm.len() as i64 / i64::from(f.channels);
        let bytes = unsafe { std::slice::from_raw_parts(pcm.as_ptr().cast::<u8>(), pcm.len() * 2) };
        self.write(stream, bytes, time, frames * 10_000_000 / i64::from(f.rate))
    }
    pub fn has_audio(&self) -> bool {
        self.audio.is_some()
    }
    /// Finish the file (writes its index).
    pub fn finish(self) -> Result<()> {
        let result = unsafe { self.writer.Finalize() };
        drop(self.writer);
        unsafe {
            let _ = MFShutdown();
        }
        result
    }
}
/// About 0.1 bit a pixel at 30 frames, 0.5 to 24 Mbit/s.
fn bitrate(size: [u32; 2]) -> u32 {
    let bits = f64::from(size[0]) * f64::from(size[1]) * FPS as f64 * 0.1;
    bits.clamp(500_000., 24_000_000.) as u32
}

/// What a decoded MP4 holds (tests and checks only).
#[derive(Debug)]
pub struct Probe {
    pub size: [u32; 2],
    /// End of the last video frame, 100 ns units.
    pub duration: i64,
    /// Each video frame's time and BGRA pixels (top row first).
    pub frames: Vec<(i64, Vec<u8>)>,
    pub audio: Option<AudioFormat>,
}
/// Decode `path` with the Media Foundation source reader.
pub fn probe(path: &Path) -> Result<Probe> {
    unsafe {
        MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
        let result = (|| {
            let mut attrs = None;
            MFCreateAttributes(&mut attrs, 1)?;
            let attrs = attrs.ok_or_else(|| fail("no attributes"))?;
            attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
            let wide: Vec<u16> = path
                .as_os_str()
                .to_string_lossy()
                .encode_utf16()
                .chain(Some(0))
                .collect();
            let reader = MFCreateSourceReaderFromURL(PCWSTR(wide.as_ptr()), &attrs)?;
            let video = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
            let audio_stream = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
            let audio = reader
                .GetNativeMediaType(audio_stream, 0)
                .ok()
                .map(|t| AudioFormat {
                    rate: t.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).unwrap_or(0),
                    channels: t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(0) as u16,
                });
            let _ = reader.SetStreamSelection(audio_stream, false);
            let want = MFCreateMediaType()?;
            want.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            want.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
            reader.SetCurrentMediaType(video, None, &want)?;
            let current = reader.GetCurrentMediaType(video)?;
            let packed = current.GetUINT64(&MF_MT_FRAME_SIZE)?;
            let size = [(packed >> 32) as u32, packed as u32];
            let mut frames = Vec::new();
            let mut duration = 0;
            loop {
                let mut flags = 0u32;
                let mut time = 0i64;
                let mut sample = None;
                reader.ReadSample(
                    video,
                    0,
                    None,
                    Some(&mut flags),
                    Some(&mut time),
                    Some(&mut sample),
                )?;
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    break;
                }
                let Some(sample) = sample else { continue };
                duration = duration.max(time + sample.GetSampleDuration().unwrap_or(FRAME));
                let buffer = sample.GetBufferByIndex(0)?;
                let (w, h) = (size[0] as usize, size[1] as usize);
                let mut pixels = Vec::with_capacity(w * h * 4);
                if let Ok(two) = buffer.cast::<IMF2DBuffer>() {
                    let mut scan0 = std::ptr::null_mut();
                    let mut pitch = 0i32;
                    two.Lock2D(&mut scan0, &mut pitch)?;
                    for y in 0..h {
                        let row = scan0.offset(y as isize * pitch as isize);
                        pixels.extend_from_slice(std::slice::from_raw_parts(row, w * 4));
                    }
                    two.Unlock2D()?;
                } else {
                    let mut data = std::ptr::null_mut();
                    let mut len = 0u32;
                    buffer.Lock(&mut data, None, Some(&mut len))?;
                    pixels.extend_from_slice(std::slice::from_raw_parts(
                        data,
                        (w * h * 4).min(len as usize),
                    ));
                    buffer.Unlock()?;
                }
                frames.push((time, pixels));
            }
            Ok(Probe {
                size,
                duration,
                frames,
                audio,
            })
        })();
        let _ = MFShutdown();
        result
    }
}

/// The recording clock: time since the start, pauses left out.
#[derive(Clone, Copy, Debug)]
struct Clock {
    start: Instant,
    paused_total: Duration,
    paused_at: Option<Instant>,
}
impl Clock {
    fn now(&self) -> Duration {
        let end = self.paused_at.unwrap_or_else(Instant::now);
        end.saturating_duration_since(self.start)
            .saturating_sub(self.paused_total)
    }
    fn units(&self) -> i64 {
        self.now().as_nanos() as i64 / 100
    }
}

struct State {
    clock: Clock,
    paused: bool,
    stop_video: bool,
    stop_audio: bool,
    stop_ticks: bool,
    /// Ticks (main wake-ups twice a second) wanted.
    ticks: bool,
    /// A new frame is in the staging texture, captured at this time.
    pending: Option<i64>,
    error: Option<String>,
    frames: u64,
}
struct Shared {
    state: Mutex<State>,
    cv: Condvar,
    wake: u32,
}
impl Shared {
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn error(&self, e: impl std::fmt::Display) {
        let mut s = self.lock();
        if s.error.is_none() {
            s.error = Some(e.to_string());
        }
        drop(s);
        self.cv.notify_all();
        crate::wallpaper::wake(self.wake);
    }
}

struct Gpu {
    context: ID3D11DeviceContext,
    staging: ID3D11Texture2D,
    /// The area of the monitor, in its pixels.
    area: [u32; 4],
}

/// What to record.
#[derive(Clone, Debug)]
pub struct Options {
    /// The monitor's bounds on the virtual screen.
    pub monitor: awl_core::Rect,
    /// Monitor-relative pixels `[x0, y0, x1, y1]`.
    pub area: [i32; 4],
    /// Video size (even sides).
    pub size: [u32; 2],
    pub microphone: bool,
    pub path: PathBuf,
    /// Thread woken for ticks and errors.
    pub wake: u32,
    /// Windows (Awl's overlays) whose capture exclusion is lifted while
    /// recording, then restored.
    pub lift: Vec<isize>,
}

/// The finished recording.
#[derive(Debug)]
pub struct Finished {
    pub duration_ms: u64,
    pub bytes: u64,
    pub size: [u32; 2],
    pub frames: u64,
    pub audio: bool,
    /// The first frame at the area's full resolution.
    pub poster: Option<Image>,
    pub error: Option<String>,
}

/// A running recording. Dropping it without `stop` stops it too.
pub struct Recorder {
    shared: Arc<Shared>,
    session: Option<GraphicsCaptureSession>,
    pool: Option<Direct3D11CaptureFramePool>,
    encoder: Option<std::thread::JoinHandle<(u64, Option<Image>)>>,
    audio: Option<std::thread::JoinHandle<()>>,
    ticker: Option<std::thread::JoinHandle<()>>,
    lifted: Vec<isize>,
    path: PathBuf,
    size: [u32; 2],
    has_audio: bool,
    /// The microphone was asked for but could not be opened.
    pub microphone_failed: bool,
}

struct SendGpu(Arc<Mutex<Gpu>>);
unsafe impl Send for SendGpu {}
unsafe impl Sync for SendGpu {}

impl Recorder {
    /// Start recording. The file is written from now on.
    pub fn start(options: Options) -> Result<Self> {
        let o = options;
        let [x0, y0, x1, y1] = o.area;
        if x1 - x0 < 2 || y1 - y0 < 2 || o.size[0] < 2 || o.size[1] < 2 {
            return Err(Error::new(E_INVALIDARG, "recording area too small"));
        }
        if !GraphicsCaptureSession::IsSupported()? {
            return Err(Error::new(
                E_NOTIMPL,
                "Windows Graphics Capture unavailable",
            ));
        }
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                clock: Clock {
                    start: Instant::now(),
                    paused_total: Duration::ZERO,
                    paused_at: None,
                },
                paused: false,
                stop_video: false,
                stop_audio: false,
                stop_ticks: false,
                ticks: true,
                pending: None,
                error: None,
                frames: 0,
            }),
            cv: Condvar::new(),
            wake: o.wake,
        });
        let mut recorder = Recorder {
            shared: shared.clone(),
            session: None,
            pool: None,
            encoder: None,
            audio: None,
            ticker: None,
            lifted: Vec::new(),
            path: o.path.clone(),
            size: o.size,
            has_audio: false,
            microphone_failed: false,
        };
        // 1. The microphone, to learn its format before the file is made.
        let mut mic: Option<(
            AudioFormat,
            std::sync::mpsc::Sender<Arc<Mutex<Option<Mp4Writer>>>>,
        )> = None;
        if o.microphone {
            let (format_tx, format_rx) = std::sync::mpsc::channel();
            let (go_tx, go_rx) = std::sync::mpsc::channel();
            let audio_shared = shared.clone();
            recorder.audio = Some(std::thread::spawn(move || {
                let _counted = Counted::new();
                microphone(audio_shared, format_tx, go_rx);
            }));
            match format_rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Ok(format)) => mic = Some((format, go_tx)),
                _ => {
                    recorder.microphone_failed = true;
                    drop(go_tx);
                    if let Some(t) = recorder.audio.take() {
                        let _ = t.join();
                    }
                }
            }
        }
        // 2. The GPU side: a device, the capture item and a staging texture.
        let gpu = unsafe {
            let mut device = None;
            let mut context = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let device = device.ok_or_else(|| fail("no capture device"))?;
            let context = context.ok_or_else(|| fail("no capture context"))?;
            let (w, h) = ((x1 - x0) as u32, (y1 - y0) as u32);
            let desc = D3D11_TEXTURE2D_DESC {
                Width: w,
                Height: h,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            };
            let mut staging = None;
            device.CreateTexture2D(&desc, None, Some(&mut staging))?;
            let staging = staging.ok_or_else(|| fail("no staging texture"))?;
            (
                device,
                Arc::new(Mutex::new(Gpu {
                    context,
                    staging,
                    area: [x0 as u32, y0 as u32, x1 as u32, y1 as u32],
                })),
            )
        };
        let (device, gpu) = gpu;
        // 3. The writer and the encoder thread.
        let writer = Arc::new(Mutex::new(None::<Mp4Writer>));
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        {
            let shared = shared.clone();
            let writer = writer.clone();
            let gpu = SendGpu(gpu.clone());
            let path = o.path.clone();
            let size = o.size;
            let audio = mic.as_ref().map(|m| m.0);
            let area = [(x1 - x0) as u32, (y1 - y0) as u32];
            recorder.encoder = Some(std::thread::spawn(move || {
                let _counted = Counted::new();
                encoder(shared, writer, gpu, path, size, area, audio, ready_tx)
            }));
        }
        let ready = ready_rx
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| Err("the encoder did not start".into()));
        if let Err(e) = ready {
            recorder.stop_threads();
            return Err(fail(e));
        }
        recorder.has_audio = mic.is_some();
        if let Some((_, go)) = mic {
            let _ = go.send(writer.clone());
        }
        // 4. Awl in the recording: lift its exclusion until stop.
        for h in &o.lift {
            let hwnd = HWND(*h as *mut _);
            let mut affinity = 0u32;
            if unsafe { GetWindowDisplayAffinity(hwnd, &mut affinity) }.is_ok()
                && affinity == WDA_EXCLUDEFROMCAPTURE.0
                && crate::screen_snapshot::exclude_from_capture(hwnd, false).is_ok()
            {
                recorder.lifted.push(*h);
            }
        }
        if !recorder.lifted.is_empty() {
            unsafe {
                let _ = DwmFlush();
                let _ = DwmFlush();
            }
        }
        // 5. Windows Graphics Capture of the monitor.
        let started = (|| -> Result<()> {
            unsafe {
                let b = o.monitor;
                let monitor = MonitorFromPoint(
                    POINT {
                        x: b.x + b.width / 2,
                        y: b.y + b.height / 2,
                    },
                    MONITOR_DEFAULTTONEAREST,
                );
                let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
                let item: GraphicsCaptureItem = interop.CreateForMonitor(monitor)?;
                let dxgi: IDXGIDevice = device.cast()?;
                let winrt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?;
                let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
                    &winrt,
                    DirectXPixelFormat::B8G8R8A8UIntNormalized,
                    2,
                    item.Size()?,
                )?;
                let handler_shared = shared.clone();
                let handler_gpu = SendGpu(gpu.clone());
                pool.FrameArrived(&TypedEventHandler::new(
                    move |pool: Ref<Direct3D11CaptureFramePool>, _| {
                        let Some(pool) = pool.as_ref() else {
                            return Ok(());
                        };
                        let frame = pool.TryGetNextFrame()?;
                        let result = arrived(&handler_shared, &handler_gpu, &frame);
                        let _ = frame.Close();
                        if let Err(e) = result {
                            handler_shared.error(e);
                        }
                        Ok(())
                    },
                ))?;
                let session = pool.CreateCaptureSession(&item)?;
                let _ = session.SetIsCursorCaptureEnabled(true);
                let _ = session.SetIsBorderRequired(false);
                // The clock starts with the capture, not with the setup
                // (the encoder can take a second to start).
                shared.lock().clock.start = Instant::now();
                session.StartCapture()?;
                recorder.session = Some(session);
                recorder.pool = Some(pool);
                Ok(())
            }
        })();
        if let Err(e) = started {
            recorder.stop_threads();
            recorder.restore();
            let _ = std::fs::remove_file(&recorder.path);
            return Err(e);
        }
        // 6. Ticks for the pill's time and size, only while wanted.
        {
            let shared = shared.clone();
            recorder.ticker = Some(std::thread::spawn(move || {
                let _counted = Counted::new();
                let mut s = shared.lock();
                while !s.stop_ticks {
                    if s.ticks {
                        let (next, _) = shared
                            .cv
                            .wait_timeout(s, Duration::from_millis(500))
                            .unwrap_or_else(|e| e.into_inner());
                        s = next;
                        if s.ticks && !s.stop_ticks {
                            crate::wallpaper::wake(shared.wake);
                        }
                    } else {
                        s = shared.cv.wait(s).unwrap_or_else(|e| e.into_inner());
                    }
                }
            }));
        }
        Ok(recorder)
    }
    /// Recorded time so far (pauses left out).
    pub fn elapsed(&self) -> Duration {
        self.shared.lock().clock.now()
    }
    /// The file's size on disk now (the live size).
    pub fn bytes(&self) -> u64 {
        std::fs::metadata(&self.path).map_or(0, |m| m.len())
    }
    pub fn size(&self) -> [u32; 2] {
        self.size
    }
    pub fn has_audio(&self) -> bool {
        self.has_audio
    }
    /// A writing error, if one happened (the recording should stop).
    pub fn error(&self) -> Option<String> {
        self.shared.lock().error.clone()
    }
    pub fn set_paused(&self, paused: bool) {
        let mut s = self.shared.lock();
        if s.paused == paused {
            return;
        }
        s.paused = paused;
        if paused {
            s.clock.paused_at = Some(Instant::now());
            s.pending = None;
        } else if let Some(at) = s.clock.paused_at.take() {
            s.clock.paused_total += at.elapsed();
        }
        drop(s);
        self.shared.cv.notify_all();
    }
    /// Wake the main thread twice a second (true) or not at all (false).
    pub fn set_ticks(&self, on: bool) {
        let mut s = self.shared.lock();
        if s.ticks != on {
            s.ticks = on;
            drop(s);
            self.shared.cv.notify_all();
        }
    }
    fn stop_threads(&mut self) {
        {
            let mut s = self.shared.lock();
            s.stop_audio = true;
        }
        self.shared.cv.notify_all();
        if let Some(t) = self.audio.take() {
            let _ = t.join();
        }
        {
            let mut s = self.shared.lock();
            s.stop_video = true;
            s.stop_ticks = true;
        }
        self.shared.cv.notify_all();
        if let Some(t) = self.ticker.take() {
            let _ = t.join();
        }
    }
    fn restore(&mut self) {
        for h in self.lifted.drain(..) {
            let _ = crate::screen_snapshot::exclude_from_capture(HWND(h as *mut _), true);
        }
    }
    /// Stop: the capture ends, the file is finished and Awl's exclusion is
    /// restored. Every recording thread has ended when this returns.
    pub fn stop(mut self) -> Finished {
        self.finish()
    }
    fn finish(&mut self) -> Finished {
        let duration = self.elapsed();
        if let Some(session) = self.session.take() {
            let _ = session.Close();
        }
        if let Some(pool) = self.pool.take() {
            let _ = pool.Close();
        }
        self.restore();
        self.stop_threads();
        let (frames, poster) = self
            .encoder
            .take()
            .and_then(|t| t.join().ok())
            .unwrap_or((0, None));
        let error = self.shared.lock().error.clone();
        Finished {
            duration_ms: duration.as_millis() as u64,
            bytes: self.bytes(),
            size: self.size,
            frames,
            audio: self.has_audio,
            poster,
            error,
        }
    }
}
impl Drop for Recorder {
    fn drop(&mut self) {
        if self.encoder.is_some() || self.session.is_some() {
            let _ = self.finish();
        }
    }
}

/// A frame arrived: copy the area into the staging texture and flag it.
fn arrived(shared: &Shared, gpu: &SendGpu, frame: &Direct3D11CaptureFrame) -> Result<()> {
    {
        let s = shared.lock();
        if s.paused || s.stop_video {
            return Ok(());
        }
    }
    let time = shared.lock().clock.units();
    unsafe {
        let texture: ID3D11Texture2D = frame
            .Surface()?
            .cast::<IDirect3DDxgiInterfaceAccess>()?
            .GetInterface()?;
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        texture.GetDesc(&mut desc);
        let g = gpu.0.lock().unwrap_or_else(|e| e.into_inner());
        let [x0, y0, x1, y1] = g.area;
        let (x1c, y1c) = (x1.min(desc.Width), y1.min(desc.Height));
        if x0 >= x1c || y0 >= y1c {
            return Err(fail("the recording area is off the monitor"));
        }
        let area = D3D11_BOX {
            left: x0,
            top: y0,
            front: 0,
            right: x1c,
            bottom: y1c,
            back: 1,
        };
        g.context
            .CopySubresourceRegion(&g.staging, 0, 0, 0, 0, &texture, 0, Some(&area));
    }
    let mut s = shared.lock();
    s.pending = Some(time);
    drop(s);
    shared.cv.notify_all();
    Ok(())
}

/// Read the staging texture into opaque BGRA rows.
fn read_staging(gpu: &SendGpu, area: [u32; 2]) -> Result<Vec<u8>> {
    let g = gpu.0.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        g.context
            .Map(&g.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
        let (w, h) = (area[0] as usize, area[1] as usize);
        let mut pixels = vec![0u8; w * h * 4];
        for y in 0..h {
            let row = std::slice::from_raw_parts(
                (mapped.pData as *const u8).add(y * mapped.RowPitch as usize),
                w * 4,
            );
            pixels[y * w * 4..(y + 1) * w * 4].copy_from_slice(row);
        }
        g.context.Unmap(&g.staging, 0);
        for p in pixels.chunks_exact_mut(4) {
            p[3] = 255;
        }
        Ok(pixels)
    }
}

#[allow(clippy::too_many_arguments)]
fn encoder(
    shared: Arc<Shared>,
    writer: Arc<Mutex<Option<Mp4Writer>>>,
    gpu: SendGpu,
    path: PathBuf,
    size: [u32; 2],
    area: [u32; 2],
    audio: Option<AudioFormat>,
    ready: std::sync::mpsc::Sender<std::result::Result<(), String>>,
) -> (u64, Option<Image>) {
    let _com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    match Mp4Writer::create(&path, size, audio) {
        Ok(w) => {
            *writer.lock().unwrap_or_else(|e| e.into_inner()) = Some(w);
            let _ = ready.send(Ok(()));
        }
        Err(e) => {
            let _ = ready.send(Err(e.to_string()));
            unsafe { CoUninitialize() };
            return (0, None);
        }
    }
    let mut scratch = Vec::new();
    let mut last: Option<(i64, Vec<u8>)> = None;
    let mut poster = None;
    let mut frames = 0u64;
    let write = |nv12: &[u8], time: i64| -> Result<()> {
        let w = writer.lock().unwrap_or_else(|e| e.into_inner());
        match w.as_ref() {
            Some(w) => w.video(nv12, time),
            None => Ok(()),
        }
    };
    loop {
        let mut s = shared.lock();
        // Wait for a pending frame whose turn has come (at most 30 a second).
        let time = loop {
            if let Some(t) = s.pending {
                let due = last.as_ref().map_or(0, |l| l.0 + FRAME);
                let now = s.clock.units();
                if s.stop_video || now >= due {
                    s.pending = None;
                    break Some(t.max(last.as_ref().map_or(0, |l| l.0 + 1)));
                }
                let wait = Duration::from_nanos(((due - now).max(1) * 100) as u64);
                s = shared
                    .cv
                    .wait_timeout(s, wait)
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
                continue;
            }
            if s.stop_video {
                break None;
            }
            s = shared.cv.wait(s).unwrap_or_else(|e| e.into_inner());
        };
        let stopping = s.stop_video;
        let end = s.clock.units();
        drop(s);
        let Some(time) = time else {
            // Stopping: repeat the last frame at the end so the length is right.
            match &last {
                Some((t, nv12)) if end > *t + 10_000 => {
                    if let Err(e) = write(nv12, end) {
                        shared.error(e);
                    }
                }
                None => {
                    // Nothing ever arrived: one black frame.
                    let black = crate::recorder::black(size);
                    if let Err(e) = write(&black, 0) {
                        shared.error(e);
                    }
                }
                _ => {}
            }
            break;
        };
        let bgra = match read_staging(&gpu, area) {
            Ok(p) => p,
            Err(e) => {
                shared.error(e);
                continue;
            }
        };
        let nv12 = awl_core::capture::nv12(
            &bgra,
            area[0],
            area[1],
            area[0] as usize * 4,
            size[0],
            size[1],
            &mut scratch,
        );
        if poster.is_none() {
            poster = Some(Image {
                pixels: bgra,
                width: area[0],
                height: area[1],
            });
        }
        if let Err(e) = write(&nv12, time) {
            shared.error(e);
        } else {
            frames += 1;
            shared.lock().frames = frames;
        }
        last = Some((time, nv12));
        if stopping {
            continue;
        }
    }
    let finished = writer.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(w) = finished {
        if let Err(e) = w.finish() {
            shared.error(e);
        }
    }
    unsafe { CoUninitialize() };
    (frames, poster)
}
fn black(size: [u32; 2]) -> Vec<u8> {
    let luma = (size[0] * size[1]) as usize;
    let mut v = vec![16u8; luma * 3 / 2];
    v[luma..].fill(128);
    v
}

/// The default microphone: report its format, wait for the writer, then
/// write its sound until stopped.
fn microphone(
    shared: Arc<Shared>,
    format: std::sync::mpsc::Sender<std::result::Result<AudioFormat, String>>,
    go: std::sync::mpsc::Receiver<Arc<Mutex<Option<Mp4Writer>>>>,
) {
    let _com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let result = unsafe { microphone_inner(&shared, &format, go) };
    if let Err(e) = result {
        // Before the start this is "no microphone"; later, a writing error.
        if format.send(Err(e.to_string())).is_err() {
            shared.error(e);
        }
    }
    unsafe { CoUninitialize() };
}
unsafe fn microphone_inner(
    shared: &Shared,
    format: &std::sync::mpsc::Sender<std::result::Result<AudioFormat, String>>,
    go: std::sync::mpsc::Receiver<Arc<Mutex<Option<Mp4Writer>>>>,
) -> Result<()> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = enumerator.GetDefaultAudioEndpoint(eCapture, eConsole)?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let mix = client.GetMixFormat()?;
        let source = Source::read(mix);
        let init = client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
            2_000_000,
            0,
            mix,
            None,
        );
        CoTaskMemFree(Some(mix as *const _));
        init?;
        let source = source.ok_or_else(|| fail("unsupported microphone format"))?;
        let event = CreateEventW(None, false, false, None)?;
        struct Event(HANDLE);
        impl Drop for Event {
            fn drop(&mut self) {
                unsafe {
                    let _ = CloseHandle(self.0);
                }
            }
        }
        let event = Event(event);
        client.SetEventHandle(event.0)?;
        let capture: IAudioCaptureClient = client.GetService()?;
        let out = AudioFormat {
            rate: if matches!(source.rate, 44_100 | 48_000) {
                source.rate
            } else {
                48_000
            },
            channels: source.channels.min(2),
        };
        let _ = format.send(Ok(out));
        // Wait for the writer (or give up when the start failed).
        let Ok(writer) = go.recv() else {
            return Ok(());
        };
        client.Start()?;
        let mut resampler = Resampler::new(source.rate, out.rate, out.channels);
        let mut next: Option<i64> = None;
        loop {
            if shared.lock().stop_audio {
                break;
            }
            let _ = WaitForSingleObject(event.0, 100);
            loop {
                let packet = capture.GetNextPacketSize()?;
                if packet == 0 {
                    break;
                }
                let mut data = std::ptr::null_mut();
                let mut count = 0u32;
                let mut flags = 0u32;
                capture.GetBuffer(&mut data, &mut count, &mut flags, None, None)?;
                let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                let samples = source.to_i16(data, count as usize, silent, out.channels);
                capture.ReleaseBuffer(count)?;
                let (paused, now) = {
                    let s = shared.lock();
                    (s.paused, s.clock.units())
                };
                if paused {
                    next = None;
                    continue;
                }
                let pcm = resampler.push(&samples);
                if pcm.is_empty() {
                    continue;
                }
                let frames = (pcm.len() / out.channels as usize) as i64;
                let length = frames * 10_000_000 / i64::from(out.rate);
                // Anchored to the recording clock; continuous while it keeps up.
                let start = match next {
                    Some(t) if (t - (now - length)).abs() < 2_000_000 => t,
                    _ => (now - length).max(0),
                };
                next = Some(start + length);
                let w = writer.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(w) = w.as_ref() {
                    w.audio(&pcm, start)?;
                }
            }
        }
        let _ = client.Stop();
        Ok(())
    }
}

/// The microphone's shared-mode format.
struct Source {
    rate: u32,
    channels: u16,
    kind: SampleKind,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SampleKind {
    F32,
    I16,
    I24,
    I32,
}
impl Source {
    unsafe fn read(mix: *const WAVEFORMATEX) -> Option<Self> {
        unsafe {
            let f = std::ptr::read_unaligned(mix);
            let tag = f.wFormatTag as u32;
            let bits = f.wBitsPerSample;
            let float = match tag {
                3 => true,
                1 => false,
                0xFFFE => {
                    // WAVEFORMATEXTENSIBLE: SubFormat starts 24 bytes in.
                    let sub = std::ptr::read_unaligned((mix as *const u8).add(24) as *const GUID);
                    match sub.data1 {
                        3 => true,
                        1 => false,
                        _ => return None,
                    }
                }
                _ => return None,
            };
            let kind = match (float, bits) {
                (true, 32) => SampleKind::F32,
                (false, 16) => SampleKind::I16,
                (false, 24) => SampleKind::I24,
                (false, 32) => SampleKind::I32,
                _ => return None,
            };
            if f.nChannels == 0 || f.nSamplesPerSec == 0 {
                return None;
            }
            Some(Self {
                rate: f.nSamplesPerSec,
                channels: f.nChannels,
                kind,
            })
        }
    }
    /// Interleaved 16-bit samples with `out` channels (the first one or two).
    unsafe fn to_i16(&self, data: *const u8, frames: usize, silent: bool, out: u16) -> Vec<i16> {
        let (ch, out) = (self.channels as usize, out as usize);
        let mut v = Vec::with_capacity(frames * out);
        if silent || data.is_null() {
            v.resize(frames * out, 0);
            return v;
        }
        let size = match self.kind {
            SampleKind::I16 => 2,
            SampleKind::I24 => 3,
            _ => 4,
        };
        for f in 0..frames {
            for c in 0..out {
                let p = unsafe { data.add((f * ch + c.min(ch - 1)) * size) };
                let s = unsafe {
                    match self.kind {
                        SampleKind::F32 => {
                            let x = std::ptr::read_unaligned(p as *const f32);
                            (x.clamp(-1., 1.) * 32767.) as i16
                        }
                        SampleKind::I16 => std::ptr::read_unaligned(p as *const i16),
                        SampleKind::I24 => {
                            let b = [*p, *p.add(1), *p.add(2)];
                            (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 16) as i16
                        }
                        SampleKind::I32 => (std::ptr::read_unaligned(p as *const i32) >> 16) as i16,
                    }
                };
                v.push(s);
            }
        }
        v
    }
}

/// Linear resampling of interleaved 16-bit sound (identity when rates match).
pub struct Resampler {
    from: u32,
    to: u32,
    channels: usize,
    position: f64,
    previous: Vec<i16>,
}
impl Resampler {
    pub fn new(from: u32, to: u32, channels: u16) -> Self {
        Self {
            from,
            to,
            channels: channels as usize,
            position: 0.,
            previous: vec![0; channels as usize],
        }
    }
    pub fn push(&mut self, input: &[i16]) -> Vec<i16> {
        if self.from == self.to {
            return input.to_vec();
        }
        let ch = self.channels;
        let frames = input.len() / ch;
        let step = f64::from(self.from) / f64::from(self.to);
        let mut out = Vec::new();
        // Frame -1 is the previous packet's last frame.
        let at = |i: isize, c: usize| -> f64 {
            if i < 0 {
                f64::from(self.previous[c])
            } else {
                f64::from(input[i as usize * ch + c])
            }
        };
        while self.position <= frames as f64 - 1. {
            let i = self.position.floor() as isize;
            let t = self.position - i as f64;
            for c in 0..ch {
                let a = at(i, c);
                let b = if i + 1 < frames as isize {
                    at(i + 1, c)
                } else {
                    a
                };
                out.push((a + (b - a) * t).round() as i16);
            }
            self.position += step;
        }
        self.position -= frames as f64;
        if frames > 0 {
            self.previous = input[(frames - 1) * ch..frames * ch].to_vec();
        }
        out
    }
}

/// "Awl Recording <stamp>.mp4" in `folder`, numbered when taken.
pub fn unique_path(folder: &Path, stamp: &str) -> PathBuf {
    let first = folder.join(format!("Awl Recording {stamp}.mp4"));
    if !first.exists() {
        return first;
    }
    (2..10_000)
        .map(|n| folder.join(format!("Awl Recording {stamp} ({n}).mp4")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}
/// Videos › Screen Recordings, created if needed.
pub fn recordings_folder() -> Result<PathBuf> {
    use windows::Win32::UI::Shell::*;
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Videos, KF_FLAG_CREATE, None)?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0 as *const _));
        let folder = PathBuf::from(text.map_err(fail)?).join("Screen Recordings");
        std::fs::create_dir_all(&folder).map_err(fail)?;
        Ok(folder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temp(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/recorder-tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
    fn average(frame: &[u8], w: usize, rows: std::ops::Range<usize>) -> f64 {
        let mut sum = 0u64;
        let mut n = 0u64;
        for y in rows {
            for x in (w / 8..w * 7 / 8).step_by(3) {
                let p = (y * w + x) * 4;
                sum += u64::from(frame[p]) + u64::from(frame[p + 1]) + u64::from(frame[p + 2]);
                n += 3;
            }
        }
        sum as f64 / n as f64
    }

    #[test]
    fn resampler_keeps_rate_and_shape() {
        let mut r = Resampler::new(44_100, 48_000, 1);
        let input: Vec<i16> = (0..44_100).map(|i| ((i % 100) * 10) as i16).collect();
        let mut out = Vec::new();
        for chunk in input.chunks(441) {
            out.extend(r.push(chunk));
        }
        assert!((out.len() as i64 - 48_000).abs() <= 2, "{}", out.len());
        let mut same = Resampler::new(48_000, 48_000, 2);
        assert_eq!(same.push(&[1, 2, 3, 4]), vec![1, 2, 3, 4]);
    }

    /// R6: generated frames and tone; decode back; the file grows while writing.
    #[test]
    #[ignore = "native Media Foundation encode/decode of generated frames into target/ only"]
    fn r6_encoder_writes_decodable_mp4_with_and_without_sound() {
        let _apartment = crate::Apartment::new().unwrap();
        let dir = temp("r6");
        for sound in [true, false] {
            let path = dir.join(format!("sound-{sound}.mp4"));
            let (w, h) = (640u32, 360u32);
            let audio = sound.then_some(AudioFormat {
                rate: 48_000,
                channels: 2,
            });
            let writer = Mp4Writer::create(&path, [w, h], audio).unwrap();
            let mut scratch = Vec::new();
            let mut seed = 7u32;
            let mut sizes = Vec::new();
            let frames = 90;
            for f in 0..frames {
                let mut bgra = vec![0u8; (w * h * 4) as usize];
                for y in 0..h as usize {
                    for x in 0..w as usize {
                        let v = if y < 90 {
                            200
                        } else if y >= 270 {
                            40
                        } else {
                            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                            (seed >> 24) as u8
                        };
                        let p = (y * w as usize + x) * 4;
                        bgra[p..p + 4].copy_from_slice(&[v, v, v, 255]);
                    }
                }
                let nv12 = awl_core::capture::nv12(&bgra, w, h, w as usize * 4, w, h, &mut scratch);
                writer.video(&nv12, f * FRAME).unwrap();
                if sound {
                    let tone: Vec<i16> = (0..1600)
                        .flat_map(|i| {
                            let t = (f * 1600 + i) as f64 / 48_000.;
                            let v = ((t * 440. * std::f64::consts::TAU).sin() * 8000.) as i16;
                            [v, v]
                        })
                        .collect();
                    writer.audio(&tone, f * FRAME).unwrap();
                }
                if f % 15 == 14 {
                    sizes.push(std::fs::metadata(&path).map_or(0, |m| m.len()));
                }
            }
            writer.finish().unwrap();
            let total = std::fs::metadata(&path).unwrap().len();
            println!("R6 sound={sound} sizes_while_writing={sizes:?} final={total}");
            assert!(
                sizes.windows(2).any(|p| p[1] > p[0]) && *sizes.last().unwrap() > 0,
                "the file grows while writing"
            );
            let probe = probe(&path).unwrap();
            assert_eq!(probe.size, [w, h]);
            let expected = frames * FRAME;
            assert!(
                (probe.duration - expected).abs() <= 1_000_000,
                "duration {} vs {expected}",
                probe.duration
            );
            let (_, last) = probe.frames.last().unwrap();
            let top = average(last, w as usize, 10..80);
            let bottom = average(last, w as usize, 280..350);
            println!(
                "R6 top={top:.1} bottom={bottom:.1} frames={}",
                probe.frames.len()
            );
            assert!((top - 200.).abs() <= 10., "top {top}");
            assert!((bottom - 40.).abs() <= 10., "bottom {bottom}");
            match (sound, probe.audio) {
                (true, Some(a)) => {
                    assert_eq!((a.rate, a.channels), (48_000, 2));
                }
                (false, None) => {}
                (s, a) => panic!("sound {s} but audio {a:?}"),
            }
        }
    }

    unsafe extern "system" fn test_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe {
            windows::Win32::UI::WindowsAndMessaging::DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
    /// R7: record a dedicated test window (excluded, lifted) that changes
    /// colour; pause; stop ends every thread and restores the exclusion.
    #[test]
    #[ignore = "native: records a dedicated test window into target/ only; no microphone"]
    fn r7_records_a_test_window_lifts_pauses_and_stops_cleanly() {
        use windows::Win32::Graphics::Gdi::*;
        use windows::Win32::UI::WindowsAndMessaging::*;
        let _apartment = crate::Apartment::new().unwrap();
        let dir = temp("r7");
        unsafe {
            let instance = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap();
            let class = w!("AwlRecorderTestWindow");
            let first = CreateSolidBrush(COLORREF(0x00303030));
            let second = CreateSolidBrush(COLORREF(0x00d0d0d0));
            let wc = WNDCLASSW {
                lpfnWndProc: Some(test_proc),
                hInstance: instance.into(),
                lpszClassName: class,
                hbrBackground: first,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class,
                w!("Awl recorder test"),
                WS_POPUP,
                120,
                120,
                320,
                240,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .unwrap();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = UpdateWindow(hwnd);
            SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE).unwrap();
            let pump = |ms: u64| {
                let end = Instant::now() + Duration::from_millis(ms);
                while Instant::now() < end {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            };
            pump(300);
            let mut rect = RECT::default();
            GetWindowRect(hwnd, &mut rect).unwrap();
            let monitor = crate::monitors()
                .unwrap()
                .into_iter()
                .find(|m| {
                    let b = m.bounds;
                    rect.left >= b.x
                        && rect.left < b.right()
                        && rect.top >= b.y
                        && rect.top < b.bottom()
                })
                .unwrap()
                .bounds;
            // Inset so no window edge is in the area.
            let area = [
                rect.left - monitor.x + 8,
                rect.top - monitor.y + 8,
                rect.right - monitor.x - 8,
                rect.bottom - monitor.y - 8,
            ];
            let path = dir.join("r7.mp4");
            let before = threads_running();
            let recorder = Recorder::start(Options {
                monitor,
                area,
                size: [304, 224],
                microphone: false,
                path: path.clone(),
                wake: crate::capture::current_thread(),
                lift: vec![hwnd.0 as isize],
            })
            .unwrap();
            let mut affinity = 0u32;
            GetWindowDisplayAffinity(hwnd, &mut affinity).unwrap();
            assert_eq!(affinity, 0, "lifted while recording");
            pump(800);
            recorder.set_paused(true);
            pump(800);
            recorder.set_paused(false);
            SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, second.0 as isize);
            let _ = InvalidateRect(Some(hwnd), None, true);
            let _ = UpdateWindow(hwnd);
            pump(800);
            assert!(recorder.bytes() > 0, "live size");
            let finished = recorder.stop();
            GetWindowDisplayAffinity(hwnd, &mut affinity).unwrap();
            let after = threads_running();
            let _ = DestroyWindow(hwnd);
            let _ = DeleteObject(first.into());
            let _ = DeleteObject(second.into());
            println!(
                "R7 duration_ms={} frames={} bytes={} error={:?} threads_before={before} after={after}",
                finished.duration_ms, finished.frames, finished.bytes, finished.error
            );
            assert_eq!(
                affinity, WDA_EXCLUDEFROMCAPTURE.0,
                "excluded again after stop"
            );
            assert_eq!(after, 0, "every recording thread ended");
            assert!(finished.error.is_none());
            assert!(finished.poster.is_some());
            // Paused time left out: about 1.6 s recorded of 2.4 s.
            assert!(
                (finished.duration_ms as i64 - 1600).abs() <= 300,
                "duration {}",
                finished.duration_ms
            );
            let probe = probe(&path).unwrap();
            assert_eq!(probe.size, [304, 224]);
            let (w, h) = (304usize, 224usize);
            let early = average(&probe.frames.first().unwrap().1, w, h / 4..h * 3 / 4);
            let late = average(&probe.frames.last().unwrap().1, w, h / 4..h * 3 / 4);
            println!(
                "R7 early={early:.1} late={late:.1} decoded_frames={}",
                probe.frames.len()
            );
            assert!((early - 48.).abs() <= 16., "first colour {early}");
            assert!((late - 208.).abs() <= 16., "second colour {late}");
            assert!(
                (probe.duration as f64 / 10_000. - finished.duration_ms as f64).abs() <= 300.,
                "file length {} vs {}",
                probe.duration,
                finished.duration_ms
            );
        }
    }
}
