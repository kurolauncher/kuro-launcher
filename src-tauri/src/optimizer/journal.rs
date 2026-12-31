//! What the boost changed, written to disk before each change with the value
//! from before. After a crash, the next start of Kuro puts everything back.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use windows::core::GUID;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_INVALID_PARAMETER, FILETIME, HANDLE};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Threading::{
    GetPriorityClass, GetProcessDefaultCpuSets, GetProcessInformation, GetProcessTimes, OpenProcess,
    ProcessMemoryPriority, ProcessPowerThrottling, SetPriorityClass, SetProcessDefaultCpuSets, SetProcessInformation,
    BELOW_NORMAL_PRIORITY_CLASS, MEMORY_PRIORITY, MEMORY_PRIORITY_INFORMATION, MEMORY_PRIORITY_LOW,
    MEMORY_PRIORITY_NORMAL, PROCESS_ACCESS_RIGHTS, PROCESS_CREATION_FLAGS, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
    PROCESS_POWER_THROTTLING_STATE, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPIF_SENDCHANGE, SPI_GETMOUSE, SPI_SETMOUSE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::RegKey;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RegVal {
    Dword(u32),
    Text(String),
}

/// A value under HKEY_CURRENT_USER. `before`: None when it didn't exist.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegSaved {
    path: String,
    name: String,
    before: Option<RegVal>,
    applied: RegVal,
}

/// A process whose scheduling changed. `created` tells it apart from another
/// process that got the same number later.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProcSaved {
    pub pid: u32,
    pub created: u64,
    /// (before, applied)
    pub priority: Option<(u32, u32)>,
    pub eco: Option<((u32, u32), (u32, u32))>,
    pub memory: Option<(u32, u32)>,
    pub cpu_sets: Option<Vec<u32>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    /// Windows power mode before "Best performance".
    power_mode: Option<String>,
    mouse: Option<[i32; 3]>,
    registry: Vec<RegSaved>,
    pub procs: Vec<ProcSaved>,
}

impl Journal {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

static PATH: OnceLock<PathBuf> = OnceLock::new();
static JOURNAL: Mutex<Option<Journal>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut Journal) -> T) -> T {
    let mut guard = JOURNAL.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(Journal::default))
}

/// False when the disk refused: the change must then not be made.
fn save(j: &Journal) -> bool {
    let Some(path) = PATH.get() else {
        // Tests: nothing to recover from.
        return cfg!(test);
    };
    if j.is_empty() {
        return std::fs::remove_file(path).is_ok() || !path.exists();
    }
    let Ok(json) = serde_json::to_vec(j) else {
        return false;
    };
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, json).is_ok() && std::fs::rename(&tmp, path).is_ok()
}

/// Reads what a previous run left. True when there is something to put back.
pub fn open(path: PathBuf) -> bool {
    let found = std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Journal>(&b).ok())
        .unwrap_or_default();
    let _ = PATH.set(path);
    with(|j| {
        *j = found;
        !j.is_empty()
    })
}

pub fn pending() -> bool {
    with(|j| !j.is_empty())
}

/* Power mode */

type GetMode = unsafe extern "system" fn(*mut GUID) -> u32;
type SetMode = unsafe extern "system" fn(*const GUID) -> u32;

/// The Windows power-mode slider. Exported by powrprof.dll but absent from the
/// SDK import library, so resolved at runtime.
fn power_mode_fns() -> Option<(GetMode, SetMode)> {
    use windows::core::{s, w};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    type RawFn = unsafe extern "system" fn() -> isize;
    unsafe {
        let lib = LoadLibraryW(w!("powrprof.dll")).ok()?;
        let get = GetProcAddress(lib, s!("PowerGetActualOverlayScheme"))?;
        let set = GetProcAddress(lib, s!("PowerSetActiveOverlayScheme"))?;
        Some((std::mem::transmute::<RawFn, GetMode>(get), std::mem::transmute::<RawFn, SetMode>(set)))
    }
}

const BEST_PERFORMANCE: GUID = GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238);

fn power_mode() -> Option<GUID> {
    let (get, _) = power_mode_fns()?;
    let mut current = GUID::zeroed();
    unsafe { (get(&mut current) == 0).then_some(current) }
}

pub fn on_battery() -> bool {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status).is_ok() && status.ACLineStatus == 0 }
}

/// "Best performance", as in Windows settings. Windows keeps one mode for
/// mains and one for battery: only the mains one is ever touched.
pub fn best_power_mode() {
    if on_battery() {
        return;
    }
    with(|j| {
        if j.power_mode.is_some() {
            return;
        }
        let (Some(current), Some((_, set))) = (power_mode(), power_mode_fns()) else {
            return;
        };
        if current == BEST_PERFORMANCE {
            return;
        }
        j.power_mode = Some(format!("{:032x}", current.to_u128()));
        if !save(j) || unsafe { set(&BEST_PERFORMANCE) } != 0 {
            j.power_mode = None;
            save(j);
        }
    })
}

pub fn power_mode_changed() -> bool {
    with(|j| j.power_mode.is_some())
}

/// None once done, the saved mode when it has to wait (on battery).
fn restore_power_mode(saved: Option<String>) -> Option<String> {
    let before = GUID::from_u128(u128::from_str_radix(saved.as_deref()?, 16).ok()?);
    if on_battery() {
        return saved;
    }
    // Moved by the user meanwhile: theirs wins.
    if power_mode().is_some_and(|m| m != BEST_PERFORMANCE) {
        return None;
    }
    let (_, set) = power_mode_fns()?;
    if unsafe { set(&before) } == 0 {
        None
    } else {
        saved
    }
}

/* Mouse */

pub fn mouse_params() -> Option<[i32; 3]> {
    let mut p = [0i32; 3];
    unsafe { SystemParametersInfoW(SPI_GETMOUSE, 0, Some(p.as_mut_ptr().cast()), Default::default()) }
        .is_ok()
        .then_some(p)
}

pub fn set_mouse_params(mut p: [i32; 3], flags: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS) -> bool {
    unsafe { SystemParametersInfoW(SPI_SETMOUSE, 0, Some(p.as_mut_ptr().cast()), flags) }.is_ok()
}

const RAW_MOUSE: [i32; 3] = [0, 0, 0];

/// Until the end of the session: Windows forgets it at the next sign-in.
pub fn raw_mouse() {
    with(|j| {
        let Some(current) = mouse_params().filter(|p| p[2] != 0 && j.mouse.is_none()) else {
            return;
        };
        j.mouse = Some(current);
        if !save(j) || !set_mouse_params(RAW_MOUSE, SPIF_SENDCHANGE) {
            j.mouse = None;
            save(j);
        }
    })
}

fn restore_mouse(saved: Option<[i32; 3]>) -> Option<[i32; 3]> {
    let before = saved?;
    if mouse_params().is_some_and(|p| p != RAW_MOUSE) || set_mouse_params(before, SPIF_SENDCHANGE) {
        None
    } else {
        saved
    }
}

/* Registry (HKEY_CURRENT_USER) */

fn read_value(path: &str, name: &str) -> Option<RegVal> {
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(path).ok()?;
    key.get_value::<u32, _>(name)
        .map(RegVal::Dword)
        .or_else(|_| key.get_value::<String, _>(name).map(RegVal::Text))
        .ok()
}

fn write_value(path: &str, name: &str, value: &RegVal) -> bool {
    let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(path) else {
        return false;
    };
    match value {
        RegVal::Dword(v) => key.set_value(name, v),
        RegVal::Text(v) => key.set_value(name, v),
    }
    .is_ok()
}

/// Sets a value for the session, or for good when the user asked for it.
pub fn set_value(path: &str, name: &str, value: RegVal, for_good: bool) {
    with(|j| {
        let known = j.registry.iter().position(|r| r.path == path && r.name == name);
        if for_good {
            if let Some(i) = known {
                j.registry.remove(i);
                save(j);
            }
        }
        let before = read_value(path, name);
        if before.as_ref() == Some(&value) {
            return;
        }
        if !for_good && known.is_none() {
            j.registry.push(RegSaved { path: path.into(), name: name.into(), before, applied: value.clone() });
            if !save(j) {
                j.registry.pop();
                return;
            }
        }
        write_value(path, name, &value);
    })
}

/// True once done.
fn restore_value(r: &RegSaved) -> bool {
    if read_value(&r.path, &r.name).as_ref() != Some(&r.applied) {
        return true; // changed since: not ours anymore
    }
    match &r.before {
        Some(v) => write_value(&r.path, &r.name, v),
        None => RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(&r.path, KEY_READ | KEY_WRITE)
            .and_then(|k| k.delete_value(&r.name))
            .is_ok(),
    }
}

/* Processes */

struct Proc(HANDLE);

impl Drop for Proc {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

enum Opened {
    Yes(Proc),
    Gone,
    Refused,
}

impl Proc {
    fn open(pid: u32, rights: PROCESS_ACCESS_RIGHTS) -> Opened {
        unsafe {
            match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | rights, false, pid) {
                Ok(h) => Opened::Yes(Proc(h)),
                Err(_) if GetLastError() == ERROR_INVALID_PARAMETER => Opened::Gone,
                Err(_) => Opened::Refused,
            }
        }
    }

    fn created(&self) -> Option<u64> {
        let (mut created, mut exited) = (FILETIME::default(), FILETIME::default());
        let (mut kernel, mut user) = (FILETIME::default(), FILETIME::default());
        unsafe { GetProcessTimes(self.0, &mut created, &mut exited, &mut kernel, &mut user) }.ok()?;
        // Exited, but something still holds it.
        if exited.dwHighDateTime != 0 {
            return None;
        }
        Some((u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
    }

    fn priority(&self) -> u32 {
        unsafe { GetPriorityClass(self.0) }
    }

    fn set_priority(&self, class: u32) -> bool {
        unsafe { SetPriorityClass(self.0, PROCESS_CREATION_FLAGS(class)) }.is_ok()
    }

    /// (control mask, state mask)
    fn eco(&self) -> (u32, u32) {
        let mut s =
            PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ..Default::default() };
        let size = std::mem::size_of_val(&s) as u32;
        match unsafe {
            GetProcessInformation(self.0, ProcessPowerThrottling, (&mut s as *mut PROCESS_POWER_THROTTLING_STATE).cast(), size)
        } {
            Ok(()) => (s.ControlMask, s.StateMask),
            Err(_) => (0, 0),
        }
    }

    fn set_eco(&self, (control, state): (u32, u32)) -> bool {
        let s = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: control,
            StateMask: state,
        };
        let size = std::mem::size_of_val(&s) as u32;
        unsafe {
            SetProcessInformation(self.0, ProcessPowerThrottling, (&s as *const PROCESS_POWER_THROTTLING_STATE).cast(), size)
        }
        .is_ok()
    }

    fn memory(&self) -> Option<u32> {
        let mut m = MEMORY_PRIORITY_INFORMATION::default();
        let size = std::mem::size_of_val(&m) as u32;
        unsafe {
            GetProcessInformation(self.0, ProcessMemoryPriority, (&mut m as *mut MEMORY_PRIORITY_INFORMATION).cast(), size)
        }
        .ok()?;
        Some(m.MemoryPriority.0)
    }

    fn set_memory(&self, level: u32) -> bool {
        let m = MEMORY_PRIORITY_INFORMATION { MemoryPriority: MEMORY_PRIORITY(level) };
        let size = std::mem::size_of_val(&m) as u32;
        unsafe {
            SetProcessInformation(self.0, ProcessMemoryPriority, (&m as *const MEMORY_PRIORITY_INFORMATION).cast(), size)
        }
        .is_ok()
    }

    fn cpu_sets(&self) -> Vec<u32> {
        let mut needed = 0u32;
        unsafe {
            let _ = GetProcessDefaultCpuSets(self.0, None, &mut needed);
            if needed == 0 {
                return Vec::new();
            }
            let mut ids = vec![0u32; needed as usize];
            if GetProcessDefaultCpuSets(self.0, Some(&mut ids), &mut needed).as_bool() {
                ids
            } else {
                Vec::new()
            }
        }
    }

    fn set_cpu_sets(&self, ids: &[u32]) -> bool {
        unsafe { SetProcessDefaultCpuSets(self.0, (!ids.is_empty()).then_some(ids)) }.as_bool()
    }
}

/// What to change on a process. `eco`: (control mask, state mask).
#[derive(Clone, Debug, Default)]
pub struct Change {
    pub pid: u32,
    /// Its parent process: what a child inherited from a slowed-down parent
    /// is not its normal state.
    pub parent: Option<u32>,
    pub priority: Option<u32>,
    pub eco: Option<(u32, u32)>,
    pub low_memory: bool,
    pub cpu_sets: Option<Vec<u32>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Done {
    pub priority: bool,
    pub eco: bool,
    pub cpu_sets: bool,
}

/// Value a child really had, when it was only inherited from `parent`.
fn before_inheritance(current: u32, parent: Option<(u32, u32)>) -> u32 {
    match parent {
        Some((before, applied)) if applied == current => before,
        _ => current,
    }
}

/// Notes the current state of every process, saves once, then changes them.
pub fn change(changes: &[Change]) -> Vec<Done> {
    let mut results = vec![Done::default(); changes.len()];
    if changes.is_empty() {
        return results;
    }
    with(|j| {
        let mut opened = Vec::new();
        for (i, c) in changes.iter().enumerate() {
            let Opened::Yes(p) = Proc::open(c.pid, PROCESS_SET_INFORMATION) else {
                continue;
            };
            let Some(created) = p.created() else {
                continue;
            };
            let parent = c
                .parent
                .and_then(|pp| j.procs.iter().find(|s| s.pid == pp && s.created < created))
                .cloned()
                .unwrap_or_default();
            let index = j.procs.iter().position(|s| s.pid == c.pid && s.created == created).unwrap_or_else(|| {
                j.procs.push(ProcSaved { pid: c.pid, created, ..Default::default() });
                j.procs.len() - 1
            });
            let saved = &mut j.procs[index];
            if let Some(class) = c.priority {
                let before =
                    saved.priority.map_or_else(|| before_inheritance(p.priority(), parent.priority), |(b, _)| b);
                saved.priority = Some((before, class));
            }
            if let Some(eco) = c.eco {
                let before = saved.eco.map_or_else(|| p.eco(), |(b, _)| b);
                saved.eco = Some((before, eco));
            }
            if c.low_memory && saved.memory.is_none() {
                saved.memory =
                    p.memory().map(|m| (before_inheritance(m, parent.memory), MEMORY_PRIORITY_LOW.0));
            }
            if c.cpu_sets.is_some() && saved.cpu_sets.is_none() {
                saved.cpu_sets = Some(p.cpu_sets());
            }
            opened.push((i, p));
        }
        if !save(j) {
            return;
        }
        for (i, p) in opened {
            let c = &changes[i];
            let done = &mut results[i];
            done.priority = c.priority.is_some_and(|class| p.set_priority(class));
            done.eco = c.eco.is_some_and(|eco| p.set_eco(eco));
            if c.low_memory {
                p.set_memory(MEMORY_PRIORITY_LOW.0);
            }
            done.cpu_sets = c.cpu_sets.as_deref().is_some_and(|ids| p.set_cpu_sets(ids));
        }
    });
    results
}

/// True once done, or when there is nothing left to put back.
fn restore_process(s: &ProcSaved) -> bool {
    let p = match Proc::open(s.pid, PROCESS_SET_INFORMATION) {
        Opened::Yes(p) => p,
        Opened::Gone => return true,
        Opened::Refused => return false,
    };
    if p.created() != Some(s.created) {
        return true;
    }
    // Anything the program (or the user) changed since is left alone.
    let mut ok = true;
    if let Some((before, applied)) = s.priority {
        ok &= p.priority() != applied || p.set_priority(before);
    }
    if let Some((before, applied)) = s.eco {
        ok &= p.eco() != applied || p.set_eco(before);
    }
    if let Some((before, applied)) = s.memory {
        ok &= p.memory() != Some(applied) || p.set_memory(before);
    }
    if let Some(before) = &s.cpu_sets {
        ok &= p.set_cpu_sets(before);
    }
    ok
}

/// Processes started by a slowed-down one inherit its low priority.
fn restore_children(procs: &[ProcSaved]) {
    if procs.iter().all(|s| s.priority.is_none()) {
        return;
    }
    let mut sys = sysinfo::System::new();
    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing());
    for (pid, info) in sys.processes() {
        let pid = pid.as_u32();
        let Some(parent) = info.parent().map(|p| p.as_u32()) else {
            continue;
        };
        if procs.iter().any(|s| s.pid == pid) {
            continue;
        }
        let Some(saved) = procs.iter().find(|s| s.pid == parent) else {
            continue;
        };
        let Some((before, applied)) = saved.priority.filter(|(_, a)| *a == BELOW_NORMAL_PRIORITY_CLASS.0) else {
            continue;
        };
        let Opened::Yes(p) = Proc::open(pid, PROCESS_SET_INFORMATION) else {
            continue;
        };
        if p.created().is_some_and(|c| c > saved.created) && p.priority() == applied {
            p.set_priority(before);
            if saved.memory.is_some() && p.memory() == Some(MEMORY_PRIORITY_LOW.0) {
                p.set_memory(MEMORY_PRIORITY_NORMAL.0);
            }
        }
    }
}

/// Puts one process back (the user switched to it).
pub fn restore_pid(pid: u32) {
    with(|j| {
        let before = j.procs.len();
        j.procs.retain(|s| s.pid != pid || !restore_process(s));
        if j.procs.len() != before {
            save(j);
        }
    })
}

/// Puts everything back. What Windows refused stays noted for the next try.
/// True when nothing is left.
pub fn restore_all() -> bool {
    with(|j| {
        if j.is_empty() {
            return true;
        }
        j.power_mode = restore_power_mode(j.power_mode.take());
        j.mouse = restore_mouse(j.mouse.take());
        j.registry.retain(|r| !restore_value(r));
        restore_children(&j.procs);
        j.procs.retain(|s| !restore_process(s));
        save(j);
        j.is_empty()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Threading::{IDLE_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS};

    // One journal per program: these tests take turns.
    static TURN: Mutex<()> = Mutex::new(());

    fn sleeper() -> std::process::Child {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .creation_flags(0x0800_0000)
            .spawn()
            .unwrap()
    }

    fn state(pid: u32) -> (u32, (u32, u32), Option<u32>) {
        match Proc::open(pid, PROCESS_SET_INFORMATION) {
            Opened::Yes(p) => (p.priority(), p.eco(), p.memory()),
            _ => panic!("process {pid} not opened"),
        }
    }

    fn slow_down(pid: u32) -> Change {
        Change {
            pid,
            priority: Some(BELOW_NORMAL_PRIORITY_CLASS.0),
            eco: Some((1, 1)),
            low_memory: true,
            ..Default::default()
        }
    }

    #[test]
    fn a_process_gets_its_own_values_back_even_from_the_file() {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let mut child = sleeper();
        let pid = child.id();
        // Not "normal": the original value must come back, not a fixed one.
        if let Opened::Yes(p) = Proc::open(pid, PROCESS_SET_INFORMATION) {
            assert!(p.set_priority(IDLE_PRIORITY_CLASS.0));
        }
        let before = state(pid);
        assert_eq!(change(&[slow_down(pid)])[0], Done { priority: true, eco: true, cpu_sets: false });
        let during = state(pid);
        assert_eq!(during.0, BELOW_NORMAL_PRIORITY_CLASS.0);
        assert_eq!(during.1, (1, 1));
        assert_eq!(during.2, Some(MEMORY_PRIORITY_LOW.0));

        // A crash: only the file is left.
        let file = with(|j| serde_json::to_vec(j).unwrap());
        with(|j| *j = serde_json::from_slice(&file).unwrap());
        assert!(restore_all());
        assert_eq!(state(pid), before);
        let _ = child.kill();
        let _ = child.wait();
    }

    #[test]
    fn another_process_with_the_same_number_is_left_alone() {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let mut child = sleeper();
        let pid = child.id();
        change(&[slow_down(pid)]);
        with(|j| j.procs[0].created -= 1);
        assert!(restore_all());
        assert_eq!(state(pid).0, BELOW_NORMAL_PRIORITY_CLASS.0);
        let _ = child.kill();
        let _ = child.wait();
    }

    #[test]
    fn a_value_the_user_changed_since_is_kept() {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let path = r"Software\Kuro\JournalTest";
        let read = |n: &str| read_value(path, n);
        write_value(path, "Kept", &RegVal::Dword(7));
        write_value(path, "Moved", &RegVal::Dword(1));
        set_value(path, "Kept", RegVal::Dword(0), false);
        set_value(path, "Moved", RegVal::Dword(0), false);
        set_value(path, "New", RegVal::Text("x".into()), false);
        set_value(path, "Wanted", RegVal::Dword(3), true);
        assert_eq!(read("Kept"), Some(RegVal::Dword(0)));
        write_value(path, "Moved", &RegVal::Dword(5));
        assert!(restore_all());
        assert_eq!(read("Kept"), Some(RegVal::Dword(7)));
        assert_eq!(read("Moved"), Some(RegVal::Dword(5)));
        assert_eq!(read("New"), None);
        assert_eq!(read("Wanted"), Some(RegVal::Dword(3)));
        let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey(path);
    }

    #[test]
    fn a_child_of_a_slowed_down_app_goes_back_to_normal() {
        let normal = NORMAL_PRIORITY_CLASS.0;
        let low = BELOW_NORMAL_PRIORITY_CLASS.0;
        assert_eq!(before_inheritance(low, Some((normal, low))), normal);
        assert_eq!(before_inheritance(IDLE_PRIORITY_CLASS.0, Some((normal, low))), IDLE_PRIORITY_CLASS.0);
        assert_eq!(before_inheritance(low, None), low);
    }
}
