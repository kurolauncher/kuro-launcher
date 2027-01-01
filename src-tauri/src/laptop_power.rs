//! Power of a laptop while a game runs.
//!
//! Asus gaming laptops (ROG, TUF) keep power modes in their firmware, the ones
//! of Armoury Crate. They are reached through the driver Asus installs, without
//! administrator rights. The firmware never tells which mode is on: the player
//! chooses the one to go back to after the game.
//!
//! With an NVIDIA card, Kuro also notes what held it back during the last game:
//! its power limit or the heat.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use serde::Serialize;
use tauri::AppHandle;
use windows::core::{s, w};
use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE};
use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::System::IO::DeviceIoControl;

use crate::models::{AfterGameMode, LaptopPower};

/* Asus */

const CONTROL_CODE: u32 = 0x0022_240C;
/// "DSTS": reads, "DEVS": writes.
const READ: u32 = 0x5354_5344;
const WRITE: u32 = 0x5356_4544;
const POWER_MODE: u32 = 0x0012_0075;
const TURBO: u32 = 1;
/// Set in the answer when the laptop has the feature.
const PRESENT: u32 = 0x1_0000;

impl AfterGameMode {
    fn number(self) -> u32 {
        match self {
            Self::Balanced => 0,
            Self::Silent => 2,
        }
    }
}

fn request(method: u32, device: u32, value: u32) -> [u8; 16] {
    let mut out = [0u8; 16];
    for (to, n) in out.chunks_exact_mut(4).zip([method, 8, device, value]) {
        to.copy_from_slice(&n.to_le_bytes());
    }
    out
}

fn call(method: u32, device: u32, value: u32) -> Option<u32> {
    let input = request(method, device, value);
    let mut output = [0u8; 16];
    let mut read = 0;
    unsafe {
        let handle = CreateFileW(
            w!(r"\\.\ATKACPI"),
            (GENERIC_READ | GENERIC_WRITE).0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
        .ok()?;
        let done = DeviceIoControl(
            handle,
            CONTROL_CODE,
            Some(input.as_ptr().cast()),
            input.len() as u32,
            Some(output.as_mut_ptr().cast()),
            output.len() as u32,
            Some(&mut read),
            None,
        );
        let _ = CloseHandle(handle);
        done.ok()?;
    }
    Some(u32::from_le_bytes([output[0], output[1], output[2], output[3]]))
}

/// This laptop has the Asus power modes.
fn has_modes() -> bool {
    static HAS: OnceLock<bool> = OnceLock::new();
    *HAS.get_or_init(|| crate::health::has_battery() && call(READ, POWER_MODE, 0).is_some_and(|v| v & PRESENT != 0))
}

fn set_mode(mode: u32) -> bool {
    call(WRITE, POWER_MODE, mode) == Some(1)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Turbo {
    Off,
    /// On for this game, and the mode to go back to.
    On(AfterGameMode),
    /// Refused, or set back mid-game: not tried again before the next one.
    Skip,
}

#[derive(Debug, PartialEq)]
enum Step {
    Nothing,
    Start,
    Stop(AfterGameMode),
}

fn next_step(state: Turbo, playing: bool, wanted: bool, on_battery: bool) -> Step {
    match state {
        Turbo::Off if playing && wanted && !on_battery => Step::Start,
        // On battery the firmware lowers the power anyway.
        Turbo::On(after) if !playing || !wanted || on_battery => Step::Stop(after),
        _ => Step::Nothing,
    }
}

static STATE: Mutex<Turbo> = Mutex::new(Turbo::Off);
static NOTE_FILE: OnceLock<PathBuf> = OnceLock::new();

/// At startup: a crash left the laptop in Turbo.
pub fn recover(file: PathBuf) {
    // A game already running waits its turn.
    let _state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let after = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice::<AfterGameMode>(&b).ok());
    let _ = NOTE_FILE.set(file.clone());
    if let Some(after) = after {
        if set_mode(after.number()) {
            let _ = std::fs::remove_file(file);
        }
    }
}

/// Every few seconds.
pub fn tick(playing: bool, wanted: LaptopPower) {
    let on_battery = crate::optimizer::on_battery();
    watch_card(playing && !on_battery);
    // Not read yet: a crash could have left a mode to put back.
    let Some(file) = NOTE_FILE.get() else { return };
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if !playing && *state == Turbo::Skip {
        *state = Turbo::Off;
    }
    match next_step(*state, playing, wanted.turbo, on_battery) {
        Step::Nothing => {}
        Step::Start => {
            *state = Turbo::Skip;
            // Noted first, for a crash.
            if !has_modes() || !serde_json::to_vec(&wanted.after).is_ok_and(|json| std::fs::write(file, json).is_ok()) {
                return;
            }
            if set_mode(TURBO) {
                *state = Turbo::On(wanted.after);
                crate::capture::record_engine_event(crate::tr!("Portable en mode Turbo pour la partie", "Laptop in Turbo mode for the game"));
            } else {
                let _ = std::fs::remove_file(file);
            }
        }
        Step::Stop(after) => {
            put_back(after);
            *state = if playing { Turbo::Skip } else { Turbo::Off };
        }
    }
}

/// Refused: the note stays, tried again at the next start.
fn put_back(after: AfterGameMode) {
    if set_mode(after.number()) {
        if let Some(file) = NOTE_FILE.get() {
            let _ = std::fs::remove_file(file);
        }
    }
}

/// Kuro closes during a game: the fans must not stay loud.
pub fn stop() {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if let Turbo::On(after) = *state {
        put_back(after);
        *state = Turbo::Off;
    }
}

#[derive(Serialize)]
pub struct LaptopPowerState {
    turbo: bool,
    after: AfterGameMode,
}

/// None when Kuro can't change the power mode of this PC.
#[tauri::command(async)]
pub fn get_laptop_power(app: AppHandle) -> Option<LaptopPowerState> {
    let LaptopPower { turbo, after } = crate::storage::load_settings(&app).laptop_power;
    has_modes().then_some(LaptopPowerState { turbo, after })
}

#[tauri::command(async)]
pub fn set_laptop_power(app: AppHandle, turbo: bool, after: AfterGameMode) -> Result<(), String> {
    let _edit = crate::storage::lock_settings();
    let mut settings = crate::storage::load_settings(&app);
    settings.laptop_power = LaptopPower { turbo, after };
    crate::storage::save_settings_to_disk(&app, &settings)
}

/// Where other makers hide the same setting: their own app.
pub fn maker_app() -> Option<&'static str> {
    let key = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE).open_subkey(r"HARDWARE\DESCRIPTION\System\BIOS").ok()?;
    let maker: String = key.get_value("SystemManufacturer").ok()?;
    if !crate::health::has_battery() || has_modes() {
        return None;
    }
    app_of(&maker)
}

fn app_of(maker: &str) -> Option<&'static str> {
    const APPS: &[(&str, &str)] = &[
        ("lenovo", "Lenovo Vantage / Legion Space"),
        ("hp", "OMEN Gaming Hub"),
        ("hewlett", "OMEN Gaming Hub"),
        ("micro-star", "MSI Center"),
        ("acer", "PredatorSense / NitroSense"),
        ("alienware", "Alienware Command Center"),
        ("dell", "Alienware Command Center"),
        ("gigabyte", "GIGABYTE Control Center"),
        ("razer", "Razer Synapse"),
        ("asus", "Armoury Crate"),
    ];
    let maker = maker.to_lowercase();
    APPS.iter().find(|(name, _)| maker.starts_with(name)).map(|(_, app)| *app)
}

/* What holds the NVIDIA card back */

/// Reasons the driver gives for a lower clock.
const BY_POWER: u64 = 0x4 | 0x80;
const BY_HEAT: u64 = 0x20 | 0x40;
/// A minute of real work at least, before saying anything.
const ENOUGH: u32 = 12;

type Device = *mut std::ffi::c_void;

#[repr(C)]
#[derive(Default)]
struct Load {
    gpu: u32,
    memory: u32,
}

struct Nvml {
    init: unsafe extern "C" fn() -> i32,
    shutdown: unsafe extern "C" fn() -> i32,
    device: unsafe extern "C" fn(u32, *mut Device) -> i32,
    usage: unsafe extern "C" fn(Device, *mut u32) -> i32,
    limits: unsafe extern "C" fn(Device, *mut u32, *mut u32) -> i32,
    load: unsafe extern "C" fn(Device, *mut Load) -> i32,
    reasons: unsafe extern "C" fn(Device, *mut u64) -> i32,
}

fn nvml() -> Option<&'static Nvml> {
    static NVML: OnceLock<Option<Nvml>> = OnceLock::new();
    NVML.get_or_init(|| unsafe {
        let dll = LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        macro_rules! function {
            ($name:literal) => {
                std::mem::transmute(GetProcAddress(dll, s!($name))?)
            };
        }
        Some(Nvml {
            init: function!("nvmlInit_v2"),
            shutdown: function!("nvmlShutdown"),
            device: function!("nvmlDeviceGetHandleByIndex_v2"),
            usage: function!("nvmlDeviceGetPowerUsage"),
            limits: function!("nvmlDeviceGetPowerManagementLimitConstraints"),
            load: function!("nvmlDeviceGetUtilizationRates"),
            reasons: function!("nvmlDeviceGetCurrentClocksThrottleReasons"),
        })
    })
    .as_ref()
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Moment {
    load: u32,
    watts: u32,
    reasons: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Session {
    busy: u32,
    by_power: u32,
    by_heat: u32,
    watts: u64,
}

impl Session {
    /// Only counts when the card works hard: at rest nothing holds it back.
    fn add(&mut self, m: Moment) {
        if m.load < 90 {
            return;
        }
        self.busy += 1;
        self.watts += u64::from(m.watts);
        self.by_power += u32::from(m.reasons & BY_POWER != 0);
        self.by_heat += u32::from(m.reasons & BY_HEAT != 0);
    }

    fn sum_up(&self, most: u32) -> Option<CardLimits> {
        (self.busy >= ENOUGH).then(|| CardLimits {
            watts: (self.watts / u64::from(self.busy)) as u32,
            most,
            by_power: self.by_power * 100 / self.busy,
            by_heat: self.by_heat * 100 / self.busy,
        })
    }
}

/// The last game, in watts and in percent of the time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardLimits {
    pub watts: u32,
    pub most: u32,
    pub by_power: u32,
    pub by_heat: u32,
}

impl CardLimits {
    pub fn too_hot(&self) -> bool {
        self.by_heat >= 25
    }

    /// Held back well below what the card can take: on a laptop, its power mode.
    pub fn starved(&self) -> bool {
        self.by_power >= 50 && self.watts * 100 < self.most * 80
    }
}

static WATCHED: Mutex<Option<Session>> = Mutex::new(None);
static LAST: Mutex<Option<CardLimits>> = Mutex::new(None);

pub fn last_game() -> Option<CardLimits> {
    *LAST.lock().unwrap_or_else(|e| e.into_inner())
}

/// Opened for the time of a game only: it would keep a laptop's card awake.
fn watch_card(playing: bool) {
    let mut watched = WATCHED.lock().unwrap_or_else(|e| e.into_inner());
    if !playing && watched.is_none() {
        return;
    }
    let Some(nvml) = nvml() else { return };
    unsafe {
        if playing {
            if watched.is_none() {
                if (nvml.init)() != 0 {
                    return;
                }
                *watched = Some(Session::default());
            }
            if let (Some(session), Some((_, now))) = (watched.as_mut(), first_card(nvml)) {
                session.add(now);
            }
        } else if let Some(session) = watched.take() {
            let most = first_card(nvml).map_or(0, |(most, _)| most);
            (nvml.shutdown)();
            if let Some(limits) = session.sum_up(most) {
                *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(limits);
            }
        }
    }
}

/// The most watts it can take, and how it is doing now.
unsafe fn first_card(nvml: &Nvml) -> Option<(u32, Moment)> {
    let mut device: Device = std::ptr::null_mut();
    let (mut least, mut most, mut milliwatts) = (0, 0, 0);
    let (mut load, mut reasons) = (Load::default(), 0);
    let read = (nvml.device)(0, &mut device) == 0
        && (nvml.load)(device, &mut load) == 0
        && (nvml.usage)(device, &mut milliwatts) == 0
        && (nvml.reasons)(device, &mut reasons) == 0;
    // Not given by every card: then nothing is said about its power.
    if (nvml.limits)(device, &mut least, &mut most) != 0 {
        most = 0;
    }
    read.then_some((most / 1000, Moment { load: load.gpu, watts: milliwatts / 1000, reasons }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_firmware_gets() {
        // "DEVS", 8 bytes, the power mode, Turbo.
        assert_eq!(request(WRITE, POWER_MODE, TURBO), [0x44, 0x45, 0x56, 0x53, 8, 0, 0, 0, 0x75, 0, 0x12, 0, 1, 0, 0, 0]);
        assert_eq!(&request(READ, POWER_MODE, 0)[..4], b"DSTS");
        assert_eq!((AfterGameMode::Balanced.number(), AfterGameMode::Silent.number()), (0, 2));
    }

    #[test]
    fn turbo_lasts_as_long_as_the_game() {
        let on = Turbo::On(AfterGameMode::Silent);
        assert_eq!(next_step(Turbo::Off, true, true, false), Step::Start);
        assert_eq!(next_step(Turbo::Off, true, false, false), Step::Nothing);
        assert_eq!(next_step(Turbo::Off, true, true, true), Step::Nothing);
        assert_eq!(next_step(on, true, true, false), Step::Nothing);
        assert_eq!(next_step(on, false, true, false), Step::Stop(AfterGameMode::Silent));
        // Unplugged, or turned off in the settings, during the game.
        assert_eq!(next_step(on, true, true, true), Step::Stop(AfterGameMode::Silent));
        assert_eq!(next_step(on, true, false, false), Step::Stop(AfterGameMode::Silent));
        assert_eq!(next_step(Turbo::Skip, true, true, false), Step::Nothing);
    }

    #[test]
    fn what_held_the_card_back() {
        let mut s = Session::default();
        let at = |load, watts, reasons| Moment { load, watts, reasons };
        for _ in 0..50 {
            s.add(at(20, 10, 1));
        }
        assert_eq!(s.sum_up(140), None);
        for n in 0..20 {
            s.add(at(97, 90, if n < 15 { 0x4 } else { 0x20 }));
        }
        let limits = s.sum_up(140).unwrap();
        assert_eq!(limits, CardLimits { watts: 90, most: 140, by_power: 75, by_heat: 25 });
        assert!(limits.starved() && limits.too_hot());
        // At its maximum: nothing to gain.
        assert!(!CardLimits { watts: 135, ..limits }.starved());
        // Unknown maximum: nothing is claimed.
        assert!(!CardLimits { most: 0, ..limits }.starved());
    }

    #[test]
    fn makers() {
        assert_eq!(app_of("LENOVO"), Some("Lenovo Vantage / Legion Space"));
        assert_eq!(app_of("Micro-Star International Co., Ltd."), Some("MSI Center"));
        assert_eq!(app_of("Framework"), None);
    }

    /// Reads only: what this PC answers.
    #[test]
    #[ignore]
    fn this_pc() {
        println!("modes {} answer {:?} fan {:?}", has_modes(), call(READ, POWER_MODE, 0), call(READ, 0x0011_0013, 0));
        println!("maker {:?}", maker_app());
        let nvml = nvml().expect("nvml");
        unsafe {
            assert_eq!((nvml.init)(), 0);
            println!("card {:?}", first_card(nvml));
            (nvml.shutdown)();
        }
    }
}
