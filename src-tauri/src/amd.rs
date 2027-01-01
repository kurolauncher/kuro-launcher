//! Radeon cards: frame rate limit and generated frames (AFMF) through AMD's own
//! library (ADLX), the same settings as in AMD Software. AMD keeps one value for
//! every game: set when the game starts, put back after it.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use windows::core::{s, w, PCWSTR};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};

type Object = *mut c_void;

/// Places of the functions in AMD's C interfaces (ISystem.h, I3DSettings.h,
/// I3DSettings1.h). AMD adds interfaces, it never reorders them.
mod place {
    pub const RELEASE: usize = 1;
    pub const QUERY: usize = 2;
    pub const SYSTEM_GPUS: usize = 1;
    pub const SYSTEM_3D: usize = 7;
    pub const LIST_SIZE: usize = 3;
    pub const LIST_AT: usize = 11;
    pub const GPU_TYPE: usize = 5;
    pub const SERVICES_LIMIT: usize = 9;
    pub const SERVICES_FRAMES: usize = 17;
    pub const IS_SUPPORTED: usize = 3;
    pub const IS_ENABLED: usize = 4;
    pub const LIMIT_RANGE: usize = 5;
    pub const LIMIT_GET: usize = 6;
    pub const LIMIT_ENABLE: usize = 7;
    pub const LIMIT_SET: usize = 8;
    pub const FRAMES_ENABLE: usize = 5;
}

const DISCRETE: i32 = 2;

macro_rules! call {
    ($object:expr, $place:expr $(, $arg:expr => $type:ty)*) => {{
        let object: Object = $object;
        let function = *(*(object as *const *const *const c_void)).add($place);
        std::mem::transmute::<*const c_void, unsafe extern "system" fn(Object $(, $type)*) -> i32>(function)(object $(, $arg)*)
    }};
}

/// 0 to 2: done, already on, already initialized.
fn done(result: i32) -> bool {
    (0..=2).contains(&result)
}

/// An AMD object, released when dropped.
struct Held(Object);

impl Held {
    unsafe fn from(fill: impl FnOnce(*mut Object) -> i32) -> Option<Self> {
        let mut object: Object = std::ptr::null_mut();
        (done(fill(&mut object)) && !object.is_null()).then_some(Self(object))
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        unsafe { call!(self.0, place::RELEASE) };
    }
}

struct Adlx {
    version: unsafe extern "C" fn(*mut u64) -> i32,
    start: unsafe extern "C" fn(u64, *mut Object) -> i32,
    stop: unsafe extern "C" fn() -> i32,
}

fn adlx() -> Option<&'static Adlx> {
    static ADLX: OnceLock<Option<Adlx>> = OnceLock::new();
    ADLX.get_or_init(|| unsafe {
        let dll = LoadLibraryExW(w!("amdadlx64.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        macro_rules! function {
            ($name:literal) => {
                std::mem::transmute(GetProcAddress(dll, s!($name))?)
            };
        }
        Some(Adlx { version: function!("ADLXQueryFullVersion"), start: function!("ADLXInitialize"), stop: function!("ADLXTerminate") })
    })
    .as_ref()
}

struct Stop(&'static Adlx);

impl Drop for Stop {
    fn drop(&mut self) {
        unsafe { (self.0.stop)() };
    }
}

/// Fields are dropped in this order: the library is stopped last.
struct Session {
    limit: Option<Held>,
    frames: Option<Held>,
    _stop: Stop,
}

impl Session {
    fn open() -> Option<Self> {
        let adlx = adlx()?;
        unsafe {
            let mut version = 0;
            let mut system: Object = std::ptr::null_mut();
            if !done((adlx.version)(&mut version)) || !done((adlx.start)(version, &mut system)) {
                return None;
            }
            let stop = Stop(adlx);
            if system.is_null() {
                return None;
            }
            let services = Held::from(|out| call!(system, place::SYSTEM_3D, out => *mut Object))?;
            let limit = main_card(system)
                .and_then(|gpu| Held::from(|out| call!(services.0, place::SERVICES_LIMIT, gpu.0 => Object, out => *mut Object)))
                .filter(|limit| yes(limit, place::IS_SUPPORTED));
            // Drivers from the end of 2023.
            let frames = Held::from(|out| call!(services.0, place::QUERY, w!("IADLX3DSettingsServices1") => PCWSTR, out => *mut Object))
                .and_then(|newer| Held::from(|out| call!(newer.0, place::SERVICES_FRAMES, out => *mut Object)))
                .filter(|frames| yes(frames, place::IS_SUPPORTED));
            drop(services);
            Some(Self { limit, frames, _stop: stop })
        }
    }

    fn range(&self) -> Option<(i32, i32)> {
        let mut range = [0i32; 3];
        let read = unsafe { call!(self.limit.as_ref()?.0, place::LIMIT_RANGE, range.as_mut_ptr() => *mut i32) };
        (done(read) && range[1] > range[0]).then_some((range[0], range[1]))
    }

    fn limit_now(&self) -> Option<Limit> {
        let limit = self.limit.as_ref()?;
        let mut fps = 0;
        let read = unsafe { call!(limit.0, place::LIMIT_GET, &mut fps => *mut i32) };
        done(read).then(|| Limit { on: yes(limit, place::IS_ENABLED), fps })
    }

    fn set_limit(&self, to: Limit) -> bool {
        let Some(limit) = &self.limit else { return false };
        unsafe {
            // The number is only taken while the limit is on.
            done(call!(limit.0, place::LIMIT_ENABLE, 1 => u8))
                && done(call!(limit.0, place::LIMIT_SET, to.fps => i32))
                && (to.on || done(call!(limit.0, place::LIMIT_ENABLE, 0 => u8)))
        }
    }

    fn frames_now(&self) -> Option<bool> {
        self.frames.as_ref().map(|f| yes(f, place::IS_ENABLED))
    }

    fn set_frames(&self, on: bool) -> bool {
        self.frames.as_ref().is_some_and(|f| done(unsafe { call!(f.0, place::FRAMES_ENABLE, u8::from(on) => u8) }))
    }
}

fn yes(object: &Held, place: usize) -> bool {
    let mut answer = 0u8;
    done(unsafe { call!(object.0, place, &mut answer => *mut u8) }) && answer != 0
}

/// The real card before the one inside the processor.
unsafe fn main_card(system: Object) -> Option<Held> {
    let gpus = Held::from(|out| call!(system, place::SYSTEM_GPUS, out => *mut Object))?;
    let count = call!(gpus.0, place::LIST_SIZE) as u32;
    let mut cards: Vec<(bool, Held)> = (0..count.min(8))
        .filter_map(|n| Held::from(|out| call!(gpus.0, place::LIST_AT, n => u32, out => *mut Object)))
        .map(|gpu| {
            let mut kind = 0;
            let read = call!(gpu.0, place::GPU_TYPE, &mut kind => *mut i32);
            (done(read) && kind == DISCRETE, gpu)
        })
        .collect();
    let best = cards.iter().position(|(discrete, _)| *discrete).unwrap_or(0);
    (!cards.is_empty()).then(|| cards.swap_remove(best).1)
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Limit {
    on: bool,
    fps: i32,
}

/// What was there, and what Kuro put instead.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Change<T> {
    before: T,
    applied: T,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Noted {
    limit: Option<Change<Limit>>,
    frames: Option<Change<bool>>,
}

/// What this card can do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Abilities {
    pub limit: bool,
    pub frames: bool,
}

/// None without a Radeon and its driver.
pub fn abilities() -> Option<Abilities> {
    static ABILITIES: OnceLock<Option<Abilities>> = OnceLock::new();
    *ABILITIES.get_or_init(|| {
        let _one_at_a_time = STATE.lock().unwrap_or_else(|e| e.into_inner());
        Session::open().map(|s| Abilities { limit: s.limit.is_some(), frames: s.frames.is_some() })
    })
}

/// What is to be put back, and since when.
#[derive(Default)]
struct State {
    noted: Noted,
    /// When the changes were made, and whether the game was seen since.
    waiting: Option<(Instant, bool)>,
}

static STATE: Mutex<State> = Mutex::new(State { noted: Noted { limit: None, frames: None }, waiting: None });
static NOTE_FILE: OnceLock<PathBuf> = OnceLock::new();

fn note(noted: &Noted) -> bool {
    let Some(path) = NOTE_FILE.get() else { return false };
    if *noted == Noted::default() {
        let _ = std::fs::remove_file(path);
        return true;
    }
    serde_json::to_vec(noted).is_ok_and(|json| std::fs::write(path, json).is_ok())
}

/// At startup: a crash left a game's settings on.
pub fn recover(file: PathBuf) {
    let found = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let _ = NOTE_FILE.set(file);
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    state.noted = found;
    put_back(&mut state);
}

/// False when the driver refused one of the settings.
pub fn apply(fps: Option<u32>, frames: bool) -> bool {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    put_back(&mut state);
    if fps.is_none() && !frames {
        return true;
    }
    // Still something of the last game: not noted twice.
    if state.noted != Noted::default() {
        return false;
    }
    let Some(session) = Session::open() else { return false };
    let noted = to_change(fps, frames, session.range(), session.limit_now(), session.frames_now());
    if !note(&noted) {
        return false;
    }
    let limit = noted.limit.is_none_or(|c| session.set_limit(c.applied));
    let made = noted.frames.is_none_or(|c| session.set_frames(c.applied));
    state.noted = noted;
    state.waiting = Some((Instant::now(), false));
    limit && made && (fps.is_none() || session.limit.is_some()) && (!frames || session.frames.is_some())
}

/// Only what differs from what the player already has.
fn to_change(fps: Option<u32>, frames: bool, range: Option<(i32, i32)>, limit_now: Option<Limit>, frames_now: Option<bool>) -> Noted {
    let limit = fps.zip(range).zip(limit_now).and_then(|((fps, (least, most)), before)| {
        let applied = Limit { on: true, fps: (fps as i32).clamp(least, most) };
        (before != applied).then_some(Change { before, applied })
    });
    let frames = (frames && frames_now == Some(false)).then_some(Change { before: false, applied: true });
    Noted { limit, frames }
}

/// Puts the original values back, unless the player changed them meanwhile.
fn put_back(state: &mut State) {
    if state.noted == Noted::default() {
        return;
    }
    let Some(session) = Session::open() else { return };
    let limit = state.noted.limit.is_none_or(|c| session.limit_now() != Some(c.applied) || session.set_limit(c.before));
    let frames = state.noted.frames.is_none_or(|c| session.frames_now() != Some(c.applied) || session.set_frames(c.before));
    if limit && frames {
        state.noted = Noted::default();
        state.waiting = None;
        note(&state.noted);
    }
}

pub fn undo() {
    put_back(&mut STATE.lock().unwrap_or_else(|e| e.into_inner()));
}

/// Every few seconds: undone after the game, or when it never started.
pub fn tick(playing: bool) {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some((since, seen)) = state.waiting.as_mut() else { return };
    *seen |= playing;
    if !playing && (*seen || since.elapsed() >= Duration::from_secs(15 * 60)) {
        put_back(&mut state);
        // Refused: again later, not every few seconds.
        if let Some(waiting) = state.waiting.as_mut() {
            *waiting = (Instant::now(), false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OFF: Limit = Limit { on: false, fps: 60 };

    #[test]
    fn only_what_differs_is_changed() {
        let range = Some((15, 500));
        let noted = to_change(Some(141), true, range, Some(OFF), Some(false));
        assert_eq!(noted.limit, Some(Change { before: OFF, applied: Limit { on: true, fps: 141 } }));
        assert_eq!(noted.frames, Some(Change { before: false, applied: true }));
        // Already as wanted: nothing to put back after the game.
        let same = to_change(Some(141), true, range, Some(Limit { on: true, fps: 141 }), Some(true));
        assert_eq!(same, Noted::default());
        // Outside what the card takes, and a card without either.
        assert_eq!(to_change(Some(900), false, range, Some(OFF), None).limit.unwrap().applied.fps, 500);
        assert_eq!(to_change(Some(141), true, None, None, None), Noted::default());
    }

    /// A fake AMD object: what each function received, at its real place.
    #[test]
    fn calls_reach_the_right_function() {
        use std::sync::atomic::{AtomicI32, AtomicU8, Ordering::SeqCst};
        static FPS: AtomicI32 = AtomicI32::new(60);
        static ON: AtomicU8 = AtomicU8::new(0);
        static RELEASED: AtomicU8 = AtomicU8::new(0);
        unsafe extern "system" fn wrong(_: Object) -> i32 {
            panic!("wrong function")
        }
        unsafe extern "system" fn release(_: Object) -> i32 {
            RELEASED.fetch_add(1, SeqCst);
            0
        }
        unsafe extern "system" fn enabled(_: Object, out: *mut u8) -> i32 {
            *out = ON.load(SeqCst);
            0
        }
        unsafe extern "system" fn range(_: Object, out: *mut i32) -> i32 {
            for (n, v) in [15, 500, 1].into_iter().enumerate() {
                *out.add(n) = v;
            }
            0
        }
        unsafe extern "system" fn get(_: Object, out: *mut i32) -> i32 {
            *out = FPS.load(SeqCst);
            0
        }
        unsafe extern "system" fn enable(_: Object, on: u8) -> i32 {
            ON.store(on, SeqCst);
            0
        }
        unsafe extern "system" fn set(_: Object, fps: i32) -> i32 {
            // As the driver does: refused while the limit is off.
            if ON.load(SeqCst) == 0 {
                return 4;
            }
            FPS.store(fps, SeqCst);
            0
        }
        unsafe extern "C" fn nothing() -> i32 {
            0
        }
        unsafe extern "C" fn version(_: *mut u64) -> i32 {
            0
        }
        unsafe extern "C" fn start(_: u64, _: *mut Object) -> i32 {
            0
        }
        static FAKE: Adlx = Adlx { version, start, stop: nothing };

        let mut table = [wrong as *const c_void; 9];
        table[1] = release as *const c_void;
        table[4] = enabled as *const c_void;
        table[5] = range as *const c_void;
        table[6] = get as *const c_void;
        table[7] = enable as *const c_void;
        table[8] = set as *const c_void;
        let mut object = table.as_ptr();
        let session = Session { limit: Some(Held((&mut object as *mut *const *const c_void).cast())), frames: None, _stop: Stop(&FAKE) };

        assert_eq!(session.range(), Some((15, 500)));
        let before = session.limit_now().unwrap();
        assert_eq!(before, OFF);
        assert!(session.set_limit(Limit { on: true, fps: 141 }));
        assert_eq!(session.limit_now(), Some(Limit { on: true, fps: 141 }));
        assert!(session.set_limit(before));
        assert_eq!(session.limit_now(), Some(OFF));
        assert!(!session.set_frames(true));
        drop(session);
        assert_eq!(RELEASED.load(SeqCst), 1);
    }
}
