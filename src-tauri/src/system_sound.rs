//! What the PC plays, straight from Windows (WASAPI loopback), as raw PCM for
//! ffmpeg. No virtual audio driver needed, and it never goes quiet: when
//! nothing plays, or the output device changes, silence keeps the clip going.

use std::io::Write;
use std::process::ChildStdin;
use std::time::{Duration, Instant};

use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator,
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, WAVEFORMATEX,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED};

const RATE: u64 = 48_000;
/// 16-bit stereo.
const FRAME: usize = 4;
/// How far the sound may run behind the clock before silence fills the gap.
const LATE: u64 = RATE / 10;

/// ffmpeg's input arguments for this source.
pub fn ffmpeg_input() -> Vec<String> {
    ["-f", "s16le", "-ar", "48000", "-ac", "2", "-i", "pipe:0"].map(String::from).to_vec()
}

struct Loopback {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    device: String,
}

impl Drop for Loopback {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

/// The id of the output Windows plays on.
fn default_output(devices: &IMMDeviceEnumerator) -> Option<String> {
    unsafe {
        let id = devices.GetDefaultAudioEndpoint(eRender, eConsole).ok()?.GetId().ok()?;
        let text = id.to_string().ok();
        CoTaskMemFree(Some(id.0 as *const _));
        text
    }
}

impl Loopback {
    fn open(devices: &IMMDeviceEnumerator) -> windows::core::Result<Self> {
        let device = default_output(devices).unwrap_or_default();
        unsafe {
            let client: IAudioClient = devices.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
            let format = WAVEFORMATEX {
                wFormatTag: 1, // PCM
                nChannels: 2,
                nSamplesPerSec: RATE as u32,
                nAvgBytesPerSec: RATE as u32 * FRAME as u32,
                nBlockAlign: FRAME as u16,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            // Windows converts whatever the device plays to that format. 1 s of buffer.
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                10_000_000,
                0,
                &format,
                None,
            )?;
            let capture: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            Ok(Self { client, capture, device })
        }
    }

    /// Adds everything played since the last call to `out`.
    fn read(&self, out: &mut Vec<u8>) -> windows::core::Result<()> {
        unsafe {
            while self.capture.GetNextPacketSize()? > 0 {
                let mut data = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                self.capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                let bytes = frames as usize * FRAME;
                if data.is_null() || flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                    out.resize(out.len() + bytes, 0);
                } else {
                    out.extend_from_slice(std::slice::from_raw_parts(data, bytes));
                }
                self.capture.ReleaseBuffer(frames)?;
            }
        }
        Ok(())
    }
}

/// Frames to add (silence) or, when negative, to drop, so the sound stays
/// within 100 ms of the clock. `total`: frames sent and about to be.
fn correction(elapsed: Duration, total: u64) -> i64 {
    let off = (elapsed.as_micros() as u64 * RATE / 1_000_000) as i64 - total as i64;
    let allowed = LATE as i64;
    if off > allowed {
        // Up to half the allowance, so sound that is only a little late still fits.
        off - allowed / 2
    } else if off < -allowed {
        off
    } else {
        0
    }
}

/// Sends the PC's sound to ffmpeg until it exits.
pub fn feed(mut ffmpeg: ChildStdin) {
    std::thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let Ok(devices) = enumerator() else {
            return feed_silence(ffmpeg);
        };
        let mut source = Loopback::open(&devices).ok();
        let mut checked = Instant::now();
        // More than the pipe holds (64 KB): returns once ffmpeg opened the sound,
        // right before it starts filming. The clock starts there.
        let lead = vec![0u8; 20_000 * FRAME];
        if ffmpeg.write_all(&lead).is_err() {
            return;
        }
        let started = Instant::now();
        let mut sent = (lead.len() / FRAME) as u64;
        // What played before that is dropped.
        let mut chunk: Vec<u8> = Vec::with_capacity(RATE as usize * FRAME);
        if source.as_ref().is_some_and(|s| s.read(&mut chunk).is_err()) {
            source = None;
        }
        chunk.clear();
        loop {
            std::thread::sleep(Duration::from_millis(10));
            if source.as_ref().is_some_and(|s| s.read(&mut chunk).is_err()) {
                source = None;
            }
            // Headset plugged in, output changed: follow it.
            if checked.elapsed() >= Duration::from_secs(2) {
                checked = Instant::now();
                let now = default_output(&devices);
                if source.as_ref().map(|s| &s.device) != now.as_ref() {
                    source = Loopback::open(&devices).ok();
                }
            }
            let pending = chunk.len() / FRAME;
            let fix = correction(started.elapsed(), sent + pending as u64);
            if fix > 0 {
                // The gap comes before what was just heard.
                chunk.splice(0..0, std::iter::repeat_n(0u8, fix as usize * FRAME));
            } else if fix < 0 {
                chunk.drain(..(fix.unsigned_abs() as usize).min(pending) * FRAME);
            }
            if chunk.is_empty() {
                continue;
            }
            if ffmpeg.write_all(&chunk).is_err() {
                return;
            }
            sent += (chunk.len() / FRAME) as u64;
            chunk.clear();
        }
    });
}

fn feed_silence(mut ffmpeg: ChildStdin) {
    let tenth = vec![0u8; RATE as usize / 10 * FRAME];
    while ffmpeg.write_all(&tenth).is_ok() {
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_follows_the_clock() {
        let second = Duration::from_secs(1);
        assert_eq!(correction(second, RATE), 0);
        // 50 ms late: the sound is on its way.
        assert_eq!(correction(second, RATE - RATE / 20), 0);
        // Nothing played for a second.
        assert_eq!(correction(second, 0), (RATE - LATE / 2) as i64);
        // A second ahead.
        assert_eq!(correction(second, RATE * 2), -(RATE as i64));
    }
}
