//! What the PC plays, straight from Windows (WASAPI loopback), as raw PCM for
//! ffmpeg. No virtual audio driver needed, and it never goes quiet: when
//! nothing plays, or the output device changes, silence keeps the clip going.
//!
//! "Game sound only" asks Windows for what the game's processes play, wherever
//! they play it. The whole PC is recorded when the game can't be told apart.

use std::collections::HashSet;
use std::ffi::c_void;
use std::io::Write;
use std::process::ChildStdin;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use windows::core::{IUnknown, IUnknown_Vtbl, Interface, GUID, HRESULT, PROPVARIANT};
use windows::Win32::Foundation::{E_FAIL, E_NOINTERFACE, S_OK};
use windows::Win32::Media::Audio::{
    eConsole, eRender, ActivateAudioInterfaceAsync, AudioSessionStateActive, IActivateAudioInterfaceAsyncOperation,
    IActivateAudioInterfaceCompletionHandler, IActivateAudioInterfaceCompletionHandler_Vtbl, IAudioCaptureClient,
    IAudioClient, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator,
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, AUDIOCLIENT_ACTIVATION_PARAMS,
    AUDIOCLIENT_ACTIVATION_PARAMS_0, AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK, AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS,
    DEVICE_STATE_ACTIVE, PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
    WAVEFORMATEX,
};
use windows::Win32::System::Com::IAgileObject;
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

/// A game that made no sound by then plays it some way Kuro can't follow.
const GAME_QUIET: Duration = Duration::from_secs(60);

/// The player wants the game alone. Read while recording: no restart needed.
static GAME_ONLY: AtomicBool = AtomicBool::new(false);
/// What is being recorded, for "Test my clips".
static RECORDING: AtomicU8 = AtomicU8::new(PC);
const PC: u8 = 0;
const GAME: u8 = 1;

pub fn set_game_only(on: bool) {
    GAME_ONLY.store(on, Ordering::Relaxed);
}

pub fn records_game_only() -> bool {
    RECORDING.load(Ordering::Relaxed) == GAME
}

/// What to listen to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wanted {
    Pc,
    /// This process and those it started.
    Game(u32),
    /// The game hasn't made a sound yet.
    Nothing,
}

/// `speaking`: the game's process heard on this PC now. `playing`: a game runs.
fn choose(game_only: bool, playing: bool, current: Option<u32>, speaking: Option<u32>, quiet_for: Duration) -> Wanted {
    if !game_only || !playing {
        return Wanted::Pc;
    }
    // A pause in the game isn't a reason to look elsewhere.
    match speaking.or(current) {
        Some(pid) => Wanted::Game(pid),
        None if quiet_for >= GAME_QUIET => Wanted::Pc,
        None => Wanted::Nothing,
    }
}

/// The game's process that plays sound now, on any output.
fn speaking(devices: &IMMDeviceEnumerator, game: &HashSet<u32>) -> Option<u32> {
    unsafe {
        let outputs = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).ok()?;
        for i in 0..outputs.GetCount().ok()? {
            let Ok(manager) = outputs.Item(i).and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)) else {
                continue;
            };
            let Ok(sessions) = manager.GetSessionEnumerator() else { continue };
            for n in 0..sessions.GetCount().unwrap_or(0) {
                let Ok(session) = sessions.GetSession(n).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
                if session.GetState().is_ok_and(|s| s == AudioSessionStateActive) {
                    if let Some(pid) = session.GetProcessId().ok().filter(|p| game.contains(p)) {
                        return Some(pid);
                    }
                }
            }
        }
        None
    }
}

struct Loopback {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    device: String,
}

/// Told by Windows when the sound of a process is ready. Written by hand: the
/// `implement` macro needs another version of windows-core than Kuro's.
#[repr(C)]
struct Ready {
    vtable: *const IActivateAudioInterfaceCompletionHandler_Vtbl,
    done: mpsc::Sender<()>,
}

unsafe extern "system" fn ready_query(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
    // Agile: Windows calls it from a thread of its own.
    let known = [IUnknown::IID, IAgileObject::IID, IActivateAudioInterfaceCompletionHandler::IID];
    if known.contains(&*iid) {
        *out = this;
        S_OK
    } else {
        *out = std::ptr::null_mut();
        E_NOINTERFACE
    }
}

/// Never freed (a few bytes per game): Windows may still hold it.
unsafe extern "system" fn ready_count(_: *mut c_void) -> u32 {
    1
}

unsafe extern "system" fn ready_completed(this: *mut c_void, _: *mut c_void) -> HRESULT {
    let _ = (*(this as *const Ready)).done.send(());
    S_OK
}

static READY_VTABLE: IActivateAudioInterfaceCompletionHandler_Vtbl = IActivateAudioInterfaceCompletionHandler_Vtbl {
    base__: IUnknown_Vtbl { QueryInterface: ready_query, AddRef: ready_count, Release: ready_count },
    ActivateCompleted: ready_completed,
};

/// Windows' client for the sound of `pid` and its children (Windows 10 2004+).
fn process_client(pid: u32) -> windows::core::Result<IAudioClient> {
    /// A PROPVARIANT holding a blob.
    #[repr(C)]
    struct Blob {
        kind: u16,
        reserved: [u16; 3],
        size: u32,
        data: *const c_void,
    }
    const VT_BLOB: u16 = 65;
    let params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    let blob = Blob {
        kind: VT_BLOB,
        reserved: [0; 3],
        size: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
        data: (&raw const params).cast(),
    };
    let (done, wait) = mpsc::channel();
    let handler: &'static Ready = Box::leak(Box::new(Ready { vtable: &READY_VTABLE, done }));
    unsafe {
        let handler = IActivateAudioInterfaceCompletionHandler::from_raw(handler as *const Ready as *mut c_void);
        let operation: IActivateAudioInterfaceAsyncOperation = ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some((&raw const blob).cast::<PROPVARIANT>()),
            &handler,
        )?;
        wait.recv_timeout(Duration::from_secs(3)).map_err(|_| windows::core::Error::from(E_FAIL))?;
        let (mut result, mut client) = (E_FAIL, None);
        operation.GetActivateResult(&mut result, &mut client)?;
        result.ok()?;
        client.ok_or(E_FAIL)?.cast()
    }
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
    /// Everything the PC plays.
    fn pc(devices: &IMMDeviceEnumerator) -> windows::core::Result<Self> {
        let device = default_output(devices).unwrap_or_default();
        Self::start(unsafe { devices.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)? }, device)
    }

    fn game(pid: u32) -> windows::core::Result<Self> {
        Self::start(process_client(pid)?, String::new())
    }

    fn start(client: IAudioClient, device: String) -> windows::core::Result<Self> {
        unsafe {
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

/// The sound being recorded, and when to look at it again.
struct Source {
    devices: IMMDeviceEnumerator,
    open: Option<Loopback>,
    now: Wanted,
    checked: Instant,
    /// Since when the game has been awaited.
    quiet_since: Instant,
    /// Processes Windows refused to record alone.
    refused: HashSet<u32>,
}

impl Source {
    fn new(devices: IMMDeviceEnumerator) -> Self {
        let now = Instant::now();
        let mut source =
            Self { devices, open: None, now: Wanted::Nothing, checked: now, quiet_since: now, refused: HashSet::new() };
        source.follow();
        source
    }

    fn wanted(&mut self) -> Wanted {
        if !GAME_ONLY.load(Ordering::Relaxed) {
            return Wanted::Pc;
        }
        let game = crate::focus_log::game_pids();
        let current = match self.now {
            Wanted::Game(pid) if game.contains(&pid) => Some(pid),
            _ => None,
        };
        // Still the same process: nothing to look for.
        let speaking = if current.is_some() { None } else { speaking(&self.devices, &game) };
        if game.is_empty() || current.or(speaking).is_some() {
            self.quiet_since = Instant::now();
        }
        choose(true, !game.is_empty(), current, speaking, self.quiet_since.elapsed())
    }

    /// Headset plugged in, output changed, game started, restarted or closed.
    fn follow(&mut self) {
        self.checked = Instant::now();
        let mut wanted = self.wanted();
        if matches!(wanted, Wanted::Game(pid) if self.refused.contains(&pid)) {
            wanted = Wanted::Pc;
        }
        let same = wanted == self.now
            && match wanted {
                Wanted::Pc => self.open.as_ref().map(|s| &s.device) == default_output(&self.devices).as_ref(),
                Wanted::Game(_) => self.open.is_some(),
                Wanted::Nothing => true,
            };
        if same {
            return;
        }
        self.now = wanted;
        self.open = match wanted {
            Wanted::Pc => Loopback::pc(&self.devices).ok(),
            Wanted::Game(pid) => match Loopback::game(pid) {
                Ok(source) => Some(source),
                Err(_) => {
                    self.refused.insert(pid);
                    self.now = Wanted::Pc;
                    Loopback::pc(&self.devices).ok()
                }
            },
            Wanted::Nothing => None,
        };
        RECORDING.store(if self.now == Wanted::Pc { PC } else { GAME }, Ordering::Relaxed);
    }

    fn read(&mut self, out: &mut Vec<u8>) {
        if self.open.as_ref().is_some_and(|s| s.read(out).is_err()) {
            self.open = None;
        }
        if self.checked.elapsed() >= Duration::from_secs(2) {
            self.follow();
        }
    }
}

/// Sends the sound to ffmpeg until it exits.
pub fn feed(mut ffmpeg: ChildStdin) {
    std::thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let Ok(devices) = enumerator() else {
            return feed_silence(ffmpeg);
        };
        let mut source = Source::new(devices);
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
        source.read(&mut chunk);
        chunk.clear();
        loop {
            std::thread::sleep(Duration::from_millis(10));
            source.read(&mut chunk);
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

    #[test]
    fn the_game_alone_when_it_can_be_told_apart() {
        let now = Duration::ZERO;
        assert_eq!(choose(false, true, None, Some(7), now), Wanted::Pc);
        assert_eq!(choose(true, false, None, None, now), Wanted::Pc);
        assert_eq!(choose(true, true, None, None, now), Wanted::Nothing);
        assert_eq!(choose(true, true, None, Some(7), now), Wanted::Game(7));
        assert_eq!(choose(true, true, Some(7), None, GAME_QUIET), Wanted::Game(7));
        assert_eq!(choose(true, true, None, None, GAME_QUIET), Wanted::Pc);
    }

    /// Two programs play: only the one asked for is heard. Plays two very
    /// quiet tones.
    #[test]
    #[ignore]
    fn hears_only_the_program_asked_for() {
        let play = |hz: u32| {
            let mut cmd = std::process::Command::new("ffplay");
            cmd.args(["-nodisp", "-autoexit", "-loglevel", "error", "-f", "lavfi"]);
            cmd.arg(format!("sine=f={hz}:d=8,volume=0.05"));
            crate::platform::no_window(&mut cmd);
            cmd.spawn().unwrap()
        };
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let (mut a, mut b) = (play(500), play(3000));
        std::thread::sleep(Duration::from_secs(2));
        let devices = enumerator().unwrap();
        println!("speaking: {:?}, a is {}", speaking(&devices, &HashSet::from([a.id()])), a.id());
        let listen = |source: Loopback| {
            let mut out = Vec::new();
            for _ in 0..100 {
                std::thread::sleep(Duration::from_millis(10));
                source.read(&mut out).unwrap();
            }
            out.chunks_exact(4).map(|f| f64::from(i16::from_le_bytes([f[0], f[1]]))).collect::<Vec<_>>()
        };
        let level = |s: &[f64], hz: f64| {
            let (mut re, mut im) = (0.0, 0.0);
            for (n, v) in s.iter().enumerate() {
                let w = std::f64::consts::TAU * hz * n as f64 / RATE as f64;
                re += v * w.cos();
                im += v * w.sin();
            }
            (re * re + im * im).sqrt() / s.len().max(1) as f64
        };
        let game = listen(Loopback::game(a.id()).expect("game sound"));
        let pc = listen(Loopback::pc(&devices).expect("pc sound"));
        println!("game: {} frames, 500 Hz {:.1}, 3000 Hz {:.1}", game.len(), level(&game, 500.0), level(&game, 3000.0));
        println!("pc:   {} frames, 500 Hz {:.1}, 3000 Hz {:.1}", pc.len(), level(&pc, 500.0), level(&pc, 3000.0));
        let _ = (a.kill(), b.kill());
        assert!(level(&game, 500.0) > 50.0 * level(&game, 3000.0));
    }
}
