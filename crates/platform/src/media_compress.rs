//! Compressor › videos (AWL_159): re-encode any video Windows can read as
//! H.264 + AAC in an MP4 at a lower bitrate (and, at high strength, a
//! smaller picture), with Media Foundation's source reader and sink
//! writer. The source is only read; the output must not exist yet and is
//! removed when the job fails or is cancelled. Nothing here logs file
//! names, paths or pixels.
use awl_core::tools::VideoPlan;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::{
    Win32::{
        Foundation::E_FAIL,
        Media::MediaFoundation::*,
        System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize},
    },
    core::*,
};

/// What a video holds, read before compressing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VideoInfo {
    pub size: [u32; 2],
    /// Frames a second as numerator / denominator.
    pub fps: (u32, u32),
    /// Length in 100 ns units.
    pub duration: i64,
    pub audio: bool,
}

fn fail(message: impl Into<String>) -> Error {
    Error::new(E_FAIL, message.into())
}
fn pack(a: u32, b: u32) -> u64 {
    (u64::from(a) << 32) | u64::from(b)
}
fn unpack(v: u64) -> (u32, u32) {
    ((v >> 32) as u32, v as u32)
}
fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// COM and Media Foundation for this thread for the length of a call.
struct Session(bool);
impl Session {
    fn new() -> Result<Self> {
        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        if let Err(e) = unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) } {
            if com {
                unsafe { CoUninitialize() };
            }
            return Err(e);
        }
        Ok(Self(com))
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
            if self.0 {
                CoUninitialize();
            }
        }
    }
}

const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const AUDIO: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

fn reader(path: &Path, processing: bool) -> Result<IMFSourceReader> {
    unsafe {
        let mut attrs = None;
        MFCreateAttributes(&mut attrs, 2)?;
        let attrs = attrs.ok_or_else(|| fail("no attributes"))?;
        attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
        if processing {
            // Decoding to NV12 at another size needs the video processor.
            attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
        }
        MFCreateSourceReaderFromURL(PCWSTR(wide(path).as_ptr()), &attrs)
    }
}
fn info_of(reader: &IMFSourceReader) -> Result<VideoInfo> {
    unsafe {
        let native = reader
            .GetNativeMediaType(VIDEO, 0)
            .map_err(|_| fail("This file has no video Windows can read"))?;
        let (w, h) = unpack(native.GetUINT64(&MF_MT_FRAME_SIZE)?);
        let (n, d) = native
            .GetUINT64(&MF_MT_FRAME_RATE)
            .map(unpack)
            .unwrap_or((30, 1));
        let fps = if n == 0 || d == 0 { (30, 1) } else { (n, d) };
        let duration = reader
            .GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION)
            .ok()
            .and_then(|v| u64::try_from(&v).ok())
            .unwrap_or(0) as i64;
        let audio = reader.GetNativeMediaType(AUDIO, 0).is_ok();
        if w == 0 || h == 0 {
            return Err(fail("empty video"));
        }
        Ok(VideoInfo {
            size: [w, h],
            fps,
            duration,
            audio,
        })
    }
}
/// The size, frame rate, length and sound of the video at `path`.
pub fn inspect(path: &Path) -> std::result::Result<VideoInfo, String> {
    let _session = Session::new().map_err(|e| e.message())?;
    let reader = reader(path, false).map_err(|_| unreadable())?;
    info_of(&reader).map_err(|e| e.message())
}
fn unreadable() -> String {
    "Windows can't read this video (for MKV or WebM, install the codec from the Microsoft Store)"
        .into()
}

/// Video and sound formats Awl asks the reader for and gives the writer.
fn decoded_video(plan: VideoPlan, fps: (u32, u32)) -> Result<IMFMediaType> {
    unsafe {
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)?;
        t.SetUINT64(&MF_MT_FRAME_SIZE, pack(plan.width, plan.height))?;
        t.SetUINT64(&MF_MT_FRAME_RATE, pack(fps.0, fps.1))?;
        t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
        t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        Ok(t)
    }
}
fn encoded_video(plan: VideoPlan, fps: (u32, u32), high: bool, rotation: u32) -> Result<IMFMediaType> {
    unsafe {
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
        t.SetUINT64(&MF_MT_FRAME_SIZE, pack(plan.width, plan.height))?;
        t.SetUINT64(&MF_MT_FRAME_RATE, pack(fps.0, fps.1))?;
        t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
        t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        t.SetUINT32(&MF_MT_AVG_BITRATE, plan.video_bps)?;
        if high {
            t.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
        }
        if rotation != 0 {
            // Phone videos: keep the "play rotated" flag.
            t.SetUINT32(&MF_MT_VIDEO_ROTATION, rotation)?;
        }
        Ok(t)
    }
}
/// 16-bit PCM the AAC encoder takes: 44.1 or 48 kHz, one or two channels.
fn pcm_for(native: &IMFMediaType) -> Result<IMFMediaType> {
    unsafe {
        let rate = native.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).unwrap_or(48_000);
        let rate = if rate == 44_100 { 44_100 } else { 48_000 };
        let channels = native.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(2).clamp(1, 2);
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
        t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
        t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, rate)?;
        t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, channels)?;
        t.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, channels * 2)?;
        t.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, rate * channels * 2)?;
        Ok(t)
    }
}
fn aac_for(pcm: &IMFMediaType, bytes_per_second: u32) -> Result<IMFMediaType> {
    unsafe {
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)?;
        t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
        t.SetUINT32(
            &MF_MT_AUDIO_SAMPLES_PER_SECOND,
            pcm.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?,
        )?;
        t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, pcm.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)?)?;
        t.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, bytes_per_second)?;
        Ok(t)
    }
}

/// The writer set up for `plan`, with its video and (optional) sound
/// stream numbers.
fn writer(
    dst: &Path,
    reader: &IMFSourceReader,
    plan: VideoPlan,
    fps: (u32, u32),
    audio: bool,
    high: bool,
    rotation: u32,
) -> Result<(IMFSinkWriter, u32, Option<u32>)> {
    unsafe {
        let mut attrs = None;
        MFCreateAttributes(&mut attrs, 1)?;
        let attrs = attrs.ok_or_else(|| fail("no attributes"))?;
        attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
        let writer = MFCreateSinkWriterFromURL(PCWSTR(wide(dst).as_ptr()), None, &attrs)?;
        let video = writer.AddStream(&encoded_video(plan, fps, high, rotation)?)?;
        writer.SetInputMediaType(video, &reader.GetCurrentMediaType(VIDEO)?, None)?;
        let sound = if audio {
            let pcm = reader.GetCurrentMediaType(AUDIO)?;
            let stream = writer.AddStream(&aac_for(&pcm, plan.audio_bytes)?)?;
            writer.SetInputMediaType(stream, &pcm, None)?;
            Some(stream)
        } else {
            None
        };
        writer.BeginWriting()?;
        Ok((writer, video, sound))
    }
}

/// Re-encode the video at `src` into a new MP4 at `dst` (which must not
/// exist) with the plan `plan_for` picks from what the video holds.
/// `progress` gets each new whole percent; a set `cancel` stops the job.
/// A stopped or failed job removes its output. Returns the MP4's size.
pub fn compress_video(
    src: &Path,
    dst: &Path,
    plan_for: impl FnOnce(&VideoInfo) -> VideoPlan,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u32),
) -> std::result::Result<u64, String> {
    // Reserve the name: never overwrite.
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dst)
        .map_err(|e| format!("Can't write {}: {e}", dst.display()))?;
    let result = (|| -> std::result::Result<u64, String> {
        let _session = Session::new().map_err(|e| e.message())?;
        let reader = reader(src, true).map_err(|_| unreadable())?;
        let info = info_of(&reader).map_err(|e| e.message())?;
        let plan = plan_for(&info);
        let rotation = unsafe {
            reader
                .GetNativeMediaType(VIDEO, 0)
                .and_then(|t| t.GetUINT32(&MF_MT_VIDEO_ROTATION))
                .unwrap_or(0)
        };
        unsafe {
            let _ = reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
            reader
                .SetStreamSelection(VIDEO, true)
                .map_err(|e| e.message())?;
            reader
                .SetCurrentMediaType(VIDEO, None, &decoded_video(plan, info.fps).map_err(|e| e.message())?)
                .map_err(|_| "Windows can't decode this video's picture".to_string())?;
        }
        let audio = info.audio
            && unsafe {
                let native = reader.GetNativeMediaType(AUDIO, 0);
                native
                    .and_then(|n| pcm_for(&n))
                    .and_then(|want| reader.SetCurrentMediaType(AUDIO, None, &want))
                    .and_then(|_| reader.SetStreamSelection(AUDIO, true))
                    .is_ok()
            };
        if info.audio && !audio {
            return Err("Windows can't decode this video's sound".into());
        }
        // High profile packs best; some encoders only take the default.
        let (writer, video, sound) = writer(dst, &reader, plan, info.fps, audio, true, rotation)
            .or_else(|_| {
                let _ = std::fs::remove_file(dst);
                writer(dst, &reader, plan, info.fps, audio, false, rotation)
            })
            .map_err(|e| format!("Couldn't start the encoder: {}", e.message()))?;
        let (mut video_done, mut sound_done) = (false, sound.is_none());
        // The time each stream has reached: the one behind is read next,
        // so the MP4 is written in order.
        let (mut video_at, mut sound_at) = (i64::MIN, i64::MIN);
        let mut base: Option<i64> = None;
        let mut shown = 0u32;
        while !(video_done && sound_done) {
            if cancel.load(Ordering::Relaxed) {
                return Err("Cancelled".into());
            }
            let is_video = sound_done || (!video_done && video_at <= sound_at);
            let (input, out) = if is_video {
                (VIDEO, video)
            } else {
                (AUDIO, sound.unwrap_or(video))
            };
            let (mut flags, mut time) = (0u32, 0i64);
            let mut sample = None;
            unsafe {
                reader.ReadSample(input, 0, None, Some(&mut flags), Some(&mut time), Some(&mut sample))
            }
            .map_err(|e| format!("Couldn't read the video: {}", e.message()))?;
            if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
                return Err("Couldn't read the video".into());
            }
            let ended = flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0;
            if sample.is_some() || flags & MF_SOURCE_READERF_STREAMTICK.0 as u32 != 0 {
                let start = *base.get_or_insert(time);
                let at = (time - start).max(0);
                if is_video {
                    video_at = at;
                } else {
                    sound_at = at;
                }
                if let Some(sample) = sample {
                    unsafe {
                        sample.SetSampleTime(at).map_err(|e| e.message())?;
                        writer
                            .WriteSample(out, &sample)
                            .map_err(|e| format!("Couldn't write the video: {}", e.message()))?;
                    }
                } else {
                    unsafe { writer.SendStreamTick(out, at) }.map_err(|e| e.message())?;
                }
                if info.duration > 0 {
                    let pct = (at as f64 / info.duration as f64 * 100.).clamp(0., 99.) as u32;
                    if pct > shown {
                        shown = pct;
                        progress(pct);
                    }
                }
            }
            if ended {
                if is_video {
                    video_done = true;
                } else {
                    sound_done = true;
                }
            }
        }
        unsafe { writer.Finalize() }
            .map_err(|e| format!("Couldn't finish the video: {}", e.message()))?;
        drop(writer);
        drop(reader);
        progress(100);
        std::fs::metadata(dst)
            .map(|m| m.len())
            .map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(dst);
    }
    result
}
