//! Short in-memory sounds (AWL_070.md: Awl Runner's jump and level-up),
//! played asynchronously with PlaySound. Only the app calls this; tests never
//! play sound.
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::core::PCWSTR;

/// Play WAV `bytes` (kept alive for the whole process) without waiting; a
/// new sound replaces one still playing.
pub fn play(bytes: &'static [u8]) {
    unsafe {
        let _ = PlaySoundW(
            PCWSTR(bytes.as_ptr().cast()),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}
