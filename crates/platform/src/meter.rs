//! Output loudness for the Media tab's visualizer (AWL_136; owner,
//! 2026-12-08): the default playback device's peak meter. A number only;
//! no audio is captured, recorded or saved. Read once per frame, only
//! while the Media tab is open and music plays.
use windows::Win32::Media::Audio::{
    eMultimedia, eRender, Endpoints::IAudioMeterInformation, IMMDeviceEnumerator,
    MMDeviceEnumerator,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};

pub struct Meter(IAudioMeterInformation);
impl Meter {
    /// The default playback device's meter (None when there is none).
    pub fn new() -> Option<Self> {
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let endpoint = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
            endpoint
                .Activate::<IAudioMeterInformation>(CLSCTX_ALL, None)
                .ok()
                .map(Self)
        }
    }
    /// Peak sample level 0..1 since the last read (None = device gone).
    pub fn peak(&self) -> Option<f32> {
        unsafe { self.0.GetPeakValue().ok() }
    }
}
