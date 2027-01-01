//! Per-game settings through the NVIDIA driver's own game profiles (NVAPI), the
//! same ones as the NVIDIA app: FPS limit, maximum performance, newest DLSS. The
//! driver keeps Smooth Motion to the NVIDIA app: it refuses it here (-160). The game isn't
//! touched. Set just before PLAY, put back after the game: the original values
//! are noted on disk first, for a crash.

use std::ffi::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use windows::core::{s, w};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};

const FPS_LIMIT: u32 = 0x1083_5002;
const POWER_MODE: u32 = 0x1057_EB71;
const PREFER_MAXIMUM: u32 = 1;
/// The driver's own DLSS in place of the game's, and which of its models.
const DLSS_OVERRIDE: u32 = 0x10E4_1E01;
const DLSS_MODEL: u32 = 0x10E4_1DF3;
const DLSS_NEWEST: u32 = 0x00FF_FFFF;
/// "K", the first transformer model: the newer ones cost RTX 20 and 30 up to a
/// fifth of their frames.
const DLSS_MODEL_K: u32 = 11;

type Handle = *mut c_void;
type Text = [u16; 2048];

const OK: i32 = 0;

/// NVDRS_SETTING, integer values only.
#[repr(C)]
struct Setting {
    version: u32,
    name: Text,
    id: u32,
    kind: u32,
    /// 0: set in this very profile (else inherited).
    location: u32,
    is_predefined: u32,
    predefined_valid: u32,
    predefined: [u32; 1025],
    current: [u32; 1025],
}

/// NVDRS_APPLICATION, first version.
#[repr(C)]
struct Application {
    version: u32,
    is_predefined: u32,
    name: Text,
    friendly: Text,
    launcher: Text,
}

#[repr(C)]
struct Profile {
    version: u32,
    name: Text,
    gpus: u32,
    is_predefined: u32,
    apps: u32,
    settings: u32,
}

fn version<T>(n: u32) -> u32 {
    size_of::<T>() as u32 | n << 16
}

fn text(s: &str) -> Text {
    let mut out = [0u16; 2048];
    for (to, from) in out.iter_mut().take(2047).zip(s.encode_utf16()) {
        *to = from;
    }
    out
}

/// A zeroed structure on the heap (they weigh 4 to 12 KB). Plain numbers only.
fn blank<T>() -> Box<T> {
    unsafe { Box::<T>::new_zeroed().assume_init() }
}

struct Api {
    create_session: unsafe extern "C" fn(*mut Handle) -> i32,
    destroy_session: unsafe extern "C" fn(Handle) -> i32,
    load: unsafe extern "C" fn(Handle) -> i32,
    save: unsafe extern "C" fn(Handle) -> i32,
    find_app: unsafe extern "C" fn(Handle, *const u16, *mut Handle, *mut Application) -> i32,
    find_profile: unsafe extern "C" fn(Handle, *const u16, *mut Handle) -> i32,
    create_profile: unsafe extern "C" fn(Handle, *mut Profile, *mut Handle) -> i32,
    delete_profile: unsafe extern "C" fn(Handle, Handle) -> i32,
    create_app: unsafe extern "C" fn(Handle, Handle, *mut Application) -> i32,
    get: unsafe extern "C" fn(Handle, Handle, u32, *mut Setting) -> i32,
    set: unsafe extern "C" fn(Handle, Handle, *mut Setting) -> i32,
    unset: unsafe extern "C" fn(Handle, Handle, u32) -> i32,
}

/// None without an NVIDIA driver.
fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let dll = LoadLibraryExW(w!("nvapi64.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let query: unsafe extern "C" fn(u32) -> *const c_char =
            std::mem::transmute(GetProcAddress(dll, s!("nvapi_QueryInterface"))?);
        /// Address of one function, by its NVAPI number.
        macro_rules! function {
            ($id:expr) => {{
                let address = query($id);
                if address.is_null() {
                    return None;
                }
                std::mem::transmute(address)
            }};
        }
        let initialize: unsafe extern "C" fn() -> i32 = function!(0x0150_E828);
        if initialize() != OK {
            return None;
        }
        Some(Api {
            create_session: function!(0x0694_D52E),
            destroy_session: function!(0xDAD9_CFF8),
            load: function!(0x375D_BD6B),
            save: function!(0xFCBC_7E14),
            find_app: function!(0xEEE5_66B2),
            find_profile: function!(0x7E4A_9A0B),
            create_profile: function!(0xCC17_6068),
            delete_profile: function!(0x1709_3206),
            create_app: function!(0x4347_A9DE),
            get: function!(0x73BF_8338),
            set: function!(0x577D_D202),
            unset: function!(0xE4A2_6362),
        })
    })
    .as_ref()
}

pub fn available() -> bool {
    api().is_some()
}

struct Session {
    api: &'static Api,
    handle: Handle,
}

impl Drop for Session {
    fn drop(&mut self) {
        unsafe { (self.api.destroy_session)(self.handle) };
    }
}

impl Session {
    fn open() -> Option<Self> {
        let api = api()?;
        let mut handle = std::ptr::null_mut();
        if unsafe { (api.create_session)(&mut handle) } != OK {
            return None;
        }
        let session = Self { api, handle };
        (unsafe { (api.load)(handle) } == OK).then_some(session)
    }

    fn save(&self) -> bool {
        unsafe { (self.api.save)(self.handle) == OK }
    }

    /// The profile a program uses ("game.exe").
    fn profile_of(&self, exe: &str) -> Option<Handle> {
        let mut profile = std::ptr::null_mut();
        let mut app = blank::<Application>();
        app.version = version::<Application>(1);
        let found = unsafe { (self.api.find_app)(self.handle, text(exe).as_ptr(), &mut profile, &mut *app) };
        (found == OK && !profile.is_null()).then_some(profile)
    }

    fn profile_named(&self, name: &str) -> Option<Handle> {
        let mut profile = std::ptr::null_mut();
        let found = unsafe { (self.api.find_profile)(self.handle, text(name).as_ptr(), &mut profile) };
        (found == OK && !profile.is_null()).then_some(profile)
    }

    /// A profile for a game NVIDIA doesn't know.
    fn new_profile(&self, name: &str, exe: &str) -> Option<Handle> {
        let mut info = blank::<Profile>();
        info.version = version::<Profile>(1);
        info.name = text(name);
        let mut profile = std::ptr::null_mut();
        let mut app = blank::<Application>();
        app.version = version::<Application>(1);
        app.name = text(exe);
        app.friendly = text(exe);
        unsafe {
            if (self.api.create_profile)(self.handle, &mut *info, &mut profile) != OK {
                return None;
            }
            if (self.api.create_app)(self.handle, profile, &mut *app) != OK {
                (self.api.delete_profile)(self.handle, profile);
                return None;
            }
        }
        Some(profile)
    }

    /// The value the player set in this profile; None when it is inherited or
    /// NVIDIA's own.
    fn own_value(&self, profile: Handle, id: u32) -> Option<u32> {
        let mut setting = blank::<Setting>();
        setting.version = version::<Setting>(1);
        let found = unsafe { (self.api.get)(self.handle, profile, id, &mut *setting) } == OK;
        (found && setting.location == 0 && setting.is_predefined == 0).then_some(setting.current[0])
    }

    fn set(&self, profile: Handle, id: u32, value: u32) -> bool {
        let mut setting = blank::<Setting>();
        setting.version = version::<Setting>(1);
        setting.id = id;
        setting.current[0] = value;
        unsafe { (self.api.set)(self.handle, profile, &mut *setting) == OK }
    }

    fn unset(&self, profile: Handle, id: u32) -> bool {
        unsafe { (self.api.unset)(self.handle, profile, id) == OK }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Change {
    exe: String,
    /// Profile made by Kuro for this game: deleted afterwards.
    created: Option<String>,
    id: u32,
    before: Option<u32>,
    applied: u32,
}

static NOTED: Mutex<Vec<Change>> = Mutex::new(Vec::new());
static NOTE_FILE: OnceLock<PathBuf> = OnceLock::new();
/// When the changes were made, and whether the game was seen since.
static WAITING: Mutex<Option<(Instant, bool)>> = Mutex::new(None);

fn note(changes: &[Change]) -> bool {
    let Some(path) = NOTE_FILE.get() else { return cfg!(test) };
    if changes.is_empty() {
        return std::fs::remove_file(path).is_ok() || !path.exists();
    }
    let tmp = path.with_extension("tmp");
    serde_json::to_vec(changes).is_ok_and(|json| std::fs::write(&tmp, json).is_ok())
        && std::fs::rename(&tmp, path).is_ok()
}

/// At startup: undoes what a crash left behind.
pub fn recover(file: PathBuf) {
    let found = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let _ = NOTE_FILE.set(file);
    *NOTED.lock().unwrap_or_else(|e| e.into_inner()) = found;
    undo();
}

/// First driver with Smooth Motion, by RTX generation.
pub fn has_smooth_motion(series: Option<u32>, driver: Option<(u32, u32)>) -> bool {
    let first = match series {
        Some(50..) => (571, 86),
        Some(40) => (590, 26),
        _ => return false,
    };
    driver.is_some_and(|d| d >= first)
}

/// What a game gets while it runs.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wanted {
    pub fps: Option<u32>,
    pub max_power: bool,
    /// The RTX generation, when the newest DLSS is wanted.
    pub dlss_for: Option<u32>,
}

impl Wanted {
    fn settings(self) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = self.fps.map(|v| (FPS_LIMIT, v)).into_iter().collect();
        if self.max_power {
            out.push((POWER_MODE, PREFER_MAXIMUM));
        }
        if let Some(series) = self.dlss_for {
            out.extend([(DLSS_OVERRIDE, 1), (DLSS_MODEL, if series >= 40 { DLSS_NEWEST } else { DLSS_MODEL_K })]);
        }
        out
    }
}

/// Whether the driver takes these settings. Tried without saving: nothing stays.
pub fn accepts(wanted: Wanted) -> bool {
    let Some(session) = Session::open() else { return false };
    let Some(profile) = session.new_profile("Kuro - trial", "kuro-trial-that-does-not-exist.exe") else { return false };
    wanted.settings().into_iter().all(|(id, value)| session.set(profile, id, value))
}

/// Applies the settings chosen for a game to the programs in its folder.
/// False when the driver refused one of them.
pub fn apply(exes: &[String], wanted: Wanted) -> bool {
    let wanted = wanted.settings();
    undo();
    let mut noted = NOTED.lock().unwrap_or_else(|e| e.into_inner());
    // Something could not be put back: its original value must not be lost.
    if wanted.is_empty() || !noted.is_empty() {
        return wanted.is_empty();
    }
    let Some(session) = Session::open() else { return false };
    let mut profiles: Vec<(Handle, &str, Option<String>)> = Vec::new();
    for exe in exes {
        if let Some(profile) = session.profile_of(exe).filter(|p| profiles.iter().all(|(known, _, _)| known != p)) {
            profiles.push((profile, exe, None));
        }
    }
    if profiles.is_empty() {
        let Some(exe) = exes.first() else { return false };
        let name = format!("Kuro - {exe}");
        let Some(profile) = session.new_profile(&name, exe) else { return false };
        profiles.push((profile, exe, Some(name)));
    }
    let mut changes = Vec::new();
    let mut refused = false;
    for (profile, exe, created) in &profiles {
        for (id, value) in &wanted {
            let before = session.own_value(*profile, *id);
            if before == Some(*value) {
                continue;
            }
            if session.set(*profile, *id, *value) {
                changes.push(Change { exe: exe.to_string(), created: created.clone(), id: *id, before, applied: *value });
            } else {
                refused = true;
            }
        }
    }
    // Nothing reaches the driver before `save`: noted first.
    if changes.is_empty() {
        return !refused;
    }
    if !note(&changes) {
        return false;
    }
    if !session.save() {
        note(&[]);
        return false;
    }
    *noted = changes;
    *WAITING.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), false));
    !refused
}

/// Puts the original values back, unless the player changed them meanwhile.
pub fn undo() {
    let mut noted = NOTED.lock().unwrap_or_else(|e| e.into_inner());
    if noted.is_empty() {
        return;
    }
    let Some(session) = Session::open() else { return };
    for change in noted.iter() {
        let Some(profile) = session.profile_of(&change.exe) else { continue };
        if session.own_value(profile, change.id) == Some(change.applied) {
            match change.before {
                Some(value) => session.set(profile, change.id, value),
                None => session.unset(profile, change.id),
            };
        }
    }
    for name in noted.iter().filter_map(|c| c.created.as_deref()).collect::<std::collections::BTreeSet<_>>() {
        if let Some(profile) = session.profile_named(name) {
            unsafe { (session.api.delete_profile)(session.handle, profile) };
        }
    }
    if session.save() {
        noted.clear();
        note(&[]);
        *WAITING.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// Every few seconds: undone after the game, or when it never started.
pub fn tick(playing: bool) {
    let done = {
        let mut waiting = WAITING.lock().unwrap_or_else(|e| e.into_inner());
        let Some((since, seen)) = waiting.as_mut() else { return };
        *seen |= playing;
        !playing && (*seen || since.elapsed() >= Duration::from_secs(15 * 60))
    };
    if done {
        undo();
    }
}

/// Names of the programs of a game, the likeliest first.
pub fn programs(dir: Option<&Path>, exe: Option<&Path>) -> Vec<String> {
    const NOT_GAMES: &[&str] = &["unins", "crash", "redist", "setup", "anticheat", "eac", "battleye", "helper", "webview"];
    let mut found: Vec<(u64, String)> = Vec::new();
    let mut folders: Vec<(PathBuf, u8)> = dir.map(|d| (d.to_path_buf(), 0)).into_iter().collect();
    let mut seen = 0;
    while let Some((folder, depth)) = folders.pop() {
        seen += 1;
        if seen > 2000 {
            break;
        }
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if kind.is_dir() && depth < 5 {
                folders.push((entry.path(), depth + 1));
            } else if kind.is_file() && name.ends_with(".exe") && !NOT_GAMES.iter().any(|n| name.contains(n)) {
                found.push((entry.metadata().map(|m| m.len()).unwrap_or(0), name));
            }
        }
    }
    // A game's own program is the big one; Unreal's is named "…-shipping".
    found.sort_by_key(|(size, name)| std::cmp::Reverse((name.contains("shipping"), *size)));
    let main = exe.and_then(|e| e.file_name()).map(|n| n.to_string_lossy().to_ascii_lowercase());
    let mut out: Vec<String> = Vec::new();
    for name in found.into_iter().map(|(_, name)| name).chain(main) {
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out.truncate(12);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structures_match_the_drivers() {
        assert_eq!(version::<Setting>(1), 0x13020);
        assert_eq!(size_of::<Application>(), 12296);
        assert_eq!(size_of::<Profile>(), 4116);
    }

    #[test]
    fn what_each_card_gets() {
        assert!(has_smooth_motion(Some(40), Some((621, 24))) && has_smooth_motion(Some(50), Some((572, 16))));
        assert!(!has_smooth_motion(Some(40), Some((581, 8))) && !has_smooth_motion(Some(30), Some((621, 24))));
        assert!(!has_smooth_motion(Some(50), None) && !has_smooth_motion(None, Some((621, 24))));
        let dlss = |series| Wanted { dlss_for: Some(series), ..Default::default() }.settings();
        assert_eq!(dlss(40), [(DLSS_OVERRIDE, 1), (DLSS_MODEL, DLSS_NEWEST)]);
        assert_eq!(dlss(30), [(DLSS_OVERRIDE, 1), (DLSS_MODEL, DLSS_MODEL_K)]);
        assert!(Wanted::default().settings().is_empty());
    }

    #[test]
    fn the_big_program_first_and_no_tools() {
        let dir = std::env::temp_dir().join(format!("kuro-programs-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Bin/Win64")).unwrap();
        for (name, size) in [("Game.exe", 10), ("Bin/Win64/Game-Win64-Shipping.exe", 5), ("UnityCrashHandler64.exe", 90), ("unins000.exe", 80)] {
            std::fs::write(dir.join(name), vec![0u8; size]).unwrap();
        }
        assert_eq!(programs(Some(&dir), None), ["game-win64-shipping.exe", "game.exe"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Writes a profile for a program that doesn't exist, then undoes it.
    /// What the driver answers to each setting, without saving anything.
    #[test]
    #[ignore]
    fn what_the_driver_takes() {
        println!("driver {:?}", crate::health::main_gpu().map(|g| (g.name, g.nvidia_driver)));
        let s = Session::open().unwrap();
        let p = s.new_profile("Kuro - trial", "kuro-trial-that-does-not-exist.exe").unwrap();
        for (id, value) in [(FPS_LIMIT, 141), (POWER_MODE, 1), (DLSS_OVERRIDE, 1), (DLSS_MODEL, DLSS_NEWEST), (DLSS_MODEL, DLSS_MODEL_K)] {
            let mut setting = blank::<Setting>();
            setting.version = version::<Setting>(1);
            setting.id = id;
            setting.current[0] = value;
            println!("{id:#x} = {value:#x}: {}", unsafe { (s.api.set)(s.handle, p, &mut *setting) });
        }
    }

    #[test]
    #[ignore]
    fn a_profile_comes_and_goes() {
        assert!(accepts(Wanted { dlss_for: Some(40), ..Default::default() }));
        assert!(Session::open().unwrap().profile_named("Kuro - trial").is_none());
        let exe = "kuro-test-no-such-game.exe".to_string();
        assert!(Session::open().unwrap().profile_of(&exe).is_none());
        assert!(apply(&[exe.clone()], Wanted { fps: Some(141), max_power: true, dlss_for: Some(40) }));
        let s = Session::open().unwrap();
        let p = s.profile_of(&exe).expect("profile");
        assert_eq!((s.own_value(p, FPS_LIMIT), s.own_value(p, POWER_MODE)), (Some(141), Some(1)));
        assert_eq!((s.own_value(p, DLSS_OVERRIDE), s.own_value(p, DLSS_MODEL)), (Some(1), Some(DLSS_NEWEST)));
        undo();
        let s = Session::open().unwrap();
        assert!(s.profile_of(&exe).is_none() && s.profile_named("Kuro - kuro-test-no-such-game.exe").is_none());
    }
}
