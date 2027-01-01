//! "Gaming health": what in Windows holds games back on this PC. Read only:
//! Kuro explains and opens the right page, the player decides.

use std::collections::BTreeSet;

use serde::Serialize;
use tauri::AppHandle;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplaySettingsW, DEVMODEW, DISPLAY_DEVICEW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP,
    ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE,
};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use winreg::enums::HKEY_LOCAL_MACHINE;
use winreg::RegKey;

use crate::models::Game;

#[derive(Serialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Ok,
    /// Worth a look.
    Warn,
    /// A choice, neither good nor bad.
    Info,
}

/// The page words it from `id`, `state` and `value`.
#[derive(Serialize, Debug)]
pub struct HealthItem {
    id: &'static str,
    state: State,
    value: String,
}

fn item(id: &'static str, warn: bool, value: impl Into<String>) -> HealthItem {
    HealthItem { id, state: if warn { State::Warn } else { State::Ok }, value: value.into() }
}

/// (refresh rate now, best one at the same resolution) of the slowest-set screen.
fn screen_hz() -> Option<(u32, u32)> {
    let mut worst: Option<(u32, u32)> = None;
    for i in 0.. {
        let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut device, 0) }.as_bool() {
            break;
        }
        if device.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP == 0 {
            continue;
        }
        let name = PCWSTR(device.DeviceName.as_ptr());
        let mode = |n: ENUM_DISPLAY_SETTINGS_MODE| {
            let mut m = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            unsafe { EnumDisplaySettingsW(name, n, &mut m) }
                .as_bool()
                .then_some((m.dmPelsWidth, m.dmPelsHeight, m.dmDisplayFrequency))
        };
        let Some((w, h, now)) = mode(ENUM_CURRENT_SETTINGS) else { continue };
        let best = (0..)
            .map_while(|n| mode(ENUM_DISPLAY_SETTINGS_MODE(n)))
            .filter(|m| (m.0, m.1) == (w, h))
            .map(|m| m.2)
            .max()
            .unwrap_or(now)
            .max(now);
        if worst.is_none_or(|(n, b)| best - now > b - n) {
            worst = Some((now, best));
        }
    }
    worst
}

/// 59.94 Hz reads as 59, 143.98 as 143: only a real gap counts.
fn below_best(now: u32, best: u32) -> bool {
    now + 5 < best
}

/// The best refresh rate of the screens.
pub fn best_hz() -> Option<u32> {
    screen_hz().map(|(_, best)| best).filter(|hz| *hz > 1)
}

/// A laptop.
pub fn has_battery() -> bool {
    let mut status = SYSTEM_POWER_STATUS::default();
    // 128: no battery, 255: unknown.
    unsafe { GetSystemPowerStatus(&mut status) }.is_ok() && status.BatteryFlag < 128
}

/// Memory integrity (HVCI) running now.
fn memory_integrity() -> Option<bool> {
    #[repr(C)]
    struct CodeIntegrity {
        length: u32,
        options: u32,
    }
    #[link(name = "ntdll")]
    extern "system" {
        fn NtQuerySystemInformation(class: u32, info: *mut CodeIntegrity, len: u32, out: *mut u32) -> i32;
    }
    const SYSTEM_CODE_INTEGRITY: u32 = 103;
    const HVCI_ENABLED: u32 = 0x400;
    let len = size_of::<CodeIntegrity>() as u32;
    let mut info = CodeIntegrity { length: len, options: 0 };
    let status = unsafe { NtQuerySystemInformation(SYSTEM_CODE_INTEGRITY, &mut info, len, std::ptr::null_mut()) };
    (status >= 0).then_some(info.options & HVCI_ENABLED != 0)
}

/// (free, total) bytes of a drive ("C:\").
fn drive_space(root: &str) -> Option<(u64, u64)> {
    let (mut free, mut total) = (0u64, 0u64);
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(root), Some(&mut free), Some(&mut total), None) }.ok()?;
    (total > 0).then_some((free, total))
}

const GB: u64 = 1024 * 1024 * 1024;

fn drive_is_full(free: u64, total: u64) -> bool {
    free < 20 * GB || free < total / 20
}

/// The drive of a folder ("D:\\").
fn drive_of(dir: &str) -> Option<String> {
    (dir.as_bytes().get(1) == Some(&b':')).then(|| format!("{}:\\", dir[..1].to_ascii_uppercase()))
}

/// Windows and the games' drives.
fn drives(games: &[Game]) -> BTreeSet<String> {
    let system = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    games
        .iter()
        .filter_map(|g| g.install_dir.as_deref())
        .chain([system.as_str()])
        .filter_map(drive_of)
        .collect()
}

/// A spinning disk, slow to load a game. None when it can't tell.
fn spins(drive: &str) -> Option<bool> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows::Win32::System::Ioctl::{
        PropertyStandardQuery, StorageDeviceSeekPenaltyProperty, DEVICE_SEEK_PENALTY_DESCRIPTOR,
        IOCTL_STORAGE_QUERY_PROPERTY, STORAGE_PROPERTY_QUERY,
    };
    use windows::Win32::System::IO::DeviceIoControl;
    let name = HSTRING::from(format!(r"\\.\{}", drive.trim_end_matches('\\')));
    unsafe {
        // No access asked for: works without administrator rights.
        let disk = CreateFileW(&name, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None).ok()?;
        let query = STORAGE_PROPERTY_QUERY {
            PropertyId: StorageDeviceSeekPenaltyProperty,
            QueryType: PropertyStandardQuery,
            ..Default::default()
        };
        let mut answer = DEVICE_SEEK_PENALTY_DESCRIPTOR::default();
        let mut len = 0u32;
        let asked = DeviceIoControl(
            disk,
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some((&raw const query).cast()),
            size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            Some((&raw mut answer).cast()),
            size_of::<DEVICE_SEEK_PENALTY_DESCRIPTOR>() as u32,
            Some(&mut len),
            None,
        );
        let _ = CloseHandle(disk);
        asked.ok()?;
        Some(answer.IncursSeekPenalty.as_bool())
    }
}

/// The graphics card that runs games.
pub struct Gpu {
    pub name: String,
    pub vram_gb: u32,
    /// Date of its driver (year, month, day).
    driver: Option<(i32, u32, u32)>,
    /// Its version, for an NVIDIA card (591.59).
    pub nvidia_driver: Option<(u32, u32)>,
}

/// "32.0.15.9159", as Windows writes 591.59.
fn nvidia_version(text: &str) -> Option<(u32, u32)> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    let number: u32 = digits.get(digits.len().checked_sub(5)?..)?.parse().ok()?;
    Some((number / 100, number % 100))
}

/// "12-4-2026": month first.
fn driver_date(text: &str) -> Option<(i32, u32, u32)> {
    let mut parts = text.split('-').map(|p| p.trim().parse::<u32>().ok());
    let (month, day, year) = (parts.next()??, parts.next()??, parts.next()??);
    ((1..=12).contains(&month) && (1..=31).contains(&day) && year > 2000).then_some((year as i32, month, day))
}

pub fn main_gpu() -> Option<Gpu> {
    let class = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}")
        .ok()?;
    class
        .enum_keys()
        .flatten()
        .filter_map(|n| class.open_subkey(n).ok())
        .filter_map(|k| {
            let name: String = k.get_value("DriverDesc").ok()?;
            let bytes: u64 = k.get_value("HardwareInformation.qwMemorySize").ok()?;
            let driver = k.get_value::<String, _>("DriverDate").ok().and_then(|d| driver_date(&d));
            let version: Option<String> = k.get_value("DriverVersion").ok().filter(|_| name.to_uppercase().contains("NVIDIA"));
            Some(Gpu { vram_gb: ((bytes + GB / 2) / GB) as u32, driver, nvidia_driver: version.as_deref().and_then(nvidia_version), name })
        })
        .max_by_key(|g| g.vram_gb)
}

/// Days since 1970 of a date.
fn day_number((year, month, day): (i32, u32, u32)) -> i64 {
    crate::platform::parse_iso8601_secs(&format!("{year:04}-{month:02}-{day:02}T00:00:00Z")).unwrap_or(0) as i64 / 86400
}

fn today() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| (d.as_secs() / 86400) as i64)
}

/// Graphics drivers come out every month or so.
const OLD_DRIVER_DAYS: i64 = 180;
/// Left on for that long, Windows and apps have piled up memory.
const LONG_UPTIME_DAYS: u64 = 7;

#[derive(Debug, Default, PartialEq)]
struct Ram {
    sticks: u32,
    slots: u32,
    /// (running at, made for), in MT/s, of the slowest stick.
    speed: Option<(u32, u32)>,
}

/// The memory sticks, from the tables the BIOS leaves (SMBIOS, type 17).
fn read_ram(tables: &[u8]) -> Ram {
    let mut ram = Ram::default();
    let mut at = 0;
    while let Some(head) = tables.get(at..at + 4) {
        let (kind, len) = (head[0], head[1] as usize);
        let Some(body) = tables.get(at..at + len).filter(|_| len >= 4) else { break };
        let word = |i: usize| body.get(i..i + 2).map(|b| u32::from(u16::from_le_bytes([b[0], b[1]])));
        if kind == 17 {
            ram.slots += 1;
            if word(0x0c).is_some_and(|size| size != 0 && size != 0xffff) {
                ram.sticks += 1;
                if let (Some(made), Some(now)) = (word(0x15), word(0x20)) {
                    let known = |v: u32| v != 0 && v != 0xffff;
                    if known(made) && known(now) && ram.speed.is_none_or(|(n, _)| now < n) {
                        ram.speed = Some((now, made));
                    }
                }
            }
        }
        // Then its texts, up to two zeros.
        let Some(end) = tables[at + len..].windows(2).position(|w| w == [0, 0]) else { break };
        at += len + end + 2;
    }
    ram
}

fn ram_sticks() -> Option<Ram> {
    use windows::Win32::System::SystemInformation::{GetSystemFirmwareTable, FIRMWARE_TABLE_PROVIDER};
    const RSMB: FIRMWARE_TABLE_PROVIDER = FIRMWARE_TABLE_PROVIDER(u32::from_be_bytes(*b"RSMB"));
    let mut raw = vec![0u8; unsafe { GetSystemFirmwareTable(RSMB, 0, None) } as usize];
    let len = unsafe { GetSystemFirmwareTable(RSMB, 0, Some(&mut raw)) } as usize;
    // Eight bytes of header come first.
    raw.get(8..len).map(read_ram).filter(|r| r.sticks > 0)
}

/// The PC goes out through Wi-Fi.
fn on_wifi() -> bool {
    use windows::Win32::NetworkManagement::IpHelper::{GetBestInterface, GetIfEntry2, IF_TYPE_IEEE80211, MIB_IF_ROW2};
    unsafe {
        let mut index = 0u32;
        // Any address of the Internet: nothing is sent.
        if GetBestInterface(u32::from_ne_bytes([1, 1, 1, 1]), &mut index) != 0 {
            return false;
        }
        let mut row = MIB_IF_ROW2 { InterfaceIndex: index, ..Default::default() };
        GetIfEntry2(&mut row).is_ok() && row.Type == IF_TYPE_IEEE80211
    }
}

const POWER_SAVER: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";

/// Programs that record or draw over games, besides Kuro.
const RECORDERS: &[(&str, &str)] = &[
    ("medal.exe", "Medal"),
    ("medalencoder.exe", "Medal"),
    ("overwolf.exe", "Overwolf"),
    ("outplayed.exe", "Outplayed"),
    ("obs64.exe", "OBS"),
    ("xsplit.core.exe", "XSplit"),
    ("action.exe", "Mirillis Action"),
    ("bandicam.exe", "Bandicam"),
    ("rtss.exe", "RivaTuner"),
    ("powder.exe", "Powder"),
    ("gamebarftserver.exe", "Xbox Game Bar"),
];

/// The build's updates have stopped for Home and Pro (dates known in late
/// 2026: 23H2 in November 2025, 24H2 in October 2026, Windows 10 before that).
fn out_of_support(build: u32, edition: &str) -> bool {
    let home_or_pro = ["Core", "Professional"].iter().any(|e| edition.starts_with(e));
    home_or_pro && build < 26200
}

#[tauri::command(async)]
pub fn get_gaming_health(app: AppHandle) -> Vec<HealthItem> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let text = |path: &str, name: &str| -> String {
        hklm.open_subkey(path).and_then(|k| k.get_value::<String, _>(name)).unwrap_or_default()
    };
    let mut out = Vec::new();

    if let Some((now, best)) = screen_hz() {
        out.push(item("screen", below_best(now, best), format!("{now}/{best}")));
    }
    let (game_mode, _) = crate::optimizer::read_windows_gaming_flags();
    out.push(item("game_mode", !game_mode, ""));
    out.push(item("windowed", !crate::optimizer::read_direct_flip_enabled(), ""));

    let (_, free_ram, total_ram, _) = crate::optimizer::read_system_telemetry();
    out.push(item("ram", free_ram < 3.0, format!("{free_ram:.1}/{total_ram:.0}")));

    let games = crate::commands::get_games_cached(&app);
    let drives = drives(&games);
    let slow: BTreeSet<&String> = drives.iter().filter(|d| spins(d) == Some(true)).collect();
    let on_slow = games.iter().filter_map(|g| drive_of(g.install_dir.as_deref()?)).filter(|d| slow.contains(d)).count();
    if on_slow > 0 {
        let names: Vec<&str> = slow.iter().map(|d| d.trim_end_matches('\\')).collect();
        out.push(item("slow_disk", true, format!("{}/{on_slow}", names.join(", "))));
    }
    let spaces: Vec<(String, u64, u64)> =
        drives.iter().cloned().filter_map(|d| drive_space(&d).map(|(f, t)| (d, f, t))).collect();
    if let Some((drive, free, _)) = spaces.iter().min_by_key(|(_, f, t)| (!drive_is_full(*f, *t), *f)) {
        let full = spaces.iter().any(|(_, f, t)| drive_is_full(*f, *t));
        out.push(item("disk", full, format!("{}/{}", drive.trim_end_matches('\\'), free / GB)));
    }

    let running = crate::proc_scan::processes();
    let recorders: BTreeSet<&str> =
        RECORDERS.iter().filter(|(exe, _)| running.iter().any(|p| p.name == *exe)).map(|(_, label)| *label).collect();
    out.push(item("recorders", !recorders.is_empty(), recorders.into_iter().collect::<Vec<_>>().join(", ")));

    if let Some(gpu) = main_gpu() {
        if let Some(date) = gpu.driver {
            let (y, m, d) = date;
            out.push(item("driver", today() - day_number(date) > OLD_DRIVER_DAYS, format!("{}/{y:04}-{m:02}-{d:02}", gpu.name)));
        }
    }
    if let Some(last) = crate::laptop_power::last_game() {
        // On a desktop, a card works at its power limit: nothing to gain.
        if has_battery() && last.starved() && !crate::storage::load_settings(&app).laptop_power.turbo {
            out.push(item("gpu_power", true, format!("{}/{}/{}", last.watts, last.most, crate::laptop_power::maker_app().unwrap_or_default())));
        }
        if last.too_hot() {
            out.push(item("gpu_heat", true, last.by_heat.to_string()));
        }
    }
    if crate::nvidia::available() && !has_battery() {
        out.push(HealthItem { id: "nvidia_app", state: State::Info, value: String::new() });
    }
    let days = unsafe { windows::Win32::System::SystemInformation::GetTickCount64() } / 86_400_000;
    if days >= LONG_UPTIME_DAYS {
        out.push(item("uptime", true, days.to_string()));
    }
    if let Some(ram) = ram_sticks() {
        if ram.sticks == 1 && ram.slots > 1 {
            out.push(item("one_stick", true, ""));
        }
        // On a laptop, nothing to set in the BIOS.
        if let Some((now, made)) = ram.speed.filter(|(now, made)| now + 200 < *made && !has_battery()) {
            out.push(item("ram_speed", true, format!("{now}/{made}")));
        }
    }
    if crate::optimizer::records_in_background() {
        out.push(item("background_recording", true, ""));
    }
    if on_wifi() {
        out.push(HealthItem { id: "wifi", state: State::Info, value: String::new() });
    }
    if crate::optimizer::on_battery() {
        out.push(item("battery", true, ""));
    } else if crate::optimizer::power_scheme_id().eq_ignore_ascii_case(POWER_SAVER) {
        out.push(item("power_saver", true, ""));
    }
    // Boot option set by old "FPS guides": slower clock. Readable without admin.
    if text(r"SYSTEM\CurrentControlSet\Control", "SystemStartOptions").to_ascii_uppercase().contains("USEPLATFORMCLOCK") {
        out.push(item("platform_clock", true, ""));
    }
    const VERSION: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = text(VERSION, "CurrentBuild").parse().unwrap_or(u32::MAX);
    out.push(item("windows", out_of_support(build, &text(VERSION, "EditionID")), text(VERSION, "DisplayVersion")));

    if let Some(on) = memory_integrity() {
        let vanguard = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Services\vgk").is_ok();
        let value = match (on, vanguard) {
            (true, true) => "on_vanguard",
            (true, false) => "on",
            (false, _) => "off",
        };
        out.push(HealthItem { id: "memory_integrity", state: State::Info, value: value.into() });
    }
    out
}

/// Puts one line right: only those Kuro can also set back from Windows' page.
#[tauri::command(async)]
pub fn fix_gaming_health(id: String) -> Result<(), String> {
    if crate::optimizer::fix_windows_setting(&id) {
        Ok(())
    } else {
        Err(crate::tr!("Windows a refusé ce changement.", "Windows refused this change."))
    }
}

/// Its automatic tuning tests the card before keeping a faster clock: Kuro
/// leaves that to NVIDIA.
fn open_nvidia_app() -> Result<(), String> {
    let folder = std::env::var_os("ProgramFiles").map(std::path::PathBuf::from).unwrap_or_default();
    let exe = folder.join(r"NVIDIA Corporation\NVIDIA app\CEF\NVIDIA App.exe");
    if exe.is_file() && std::process::Command::new(&exe).spawn().is_ok() {
        return Ok(());
    }
    crate::platform::open_uri("https://www.nvidia.com/software/nvidia-app/")
}

/// Opens the Windows page of one line.
#[tauri::command]
pub fn open_health_page(id: String) -> Result<(), String> {
    let page = match id.as_str() {
        "nvidia_app" => return open_nvidia_app(),
        "screen" => "ms-settings:display-advanced",
        "game_mode" => "ms-settings:gaming-gamemode",
        "windowed" => "ms-settings:display-advancedgraphics",
        "disk" => "ms-settings:storagesense",
        "battery" | "power_saver" => "ms-settings:powersleep",
        "background_recording" => "ms-settings:gaming-gamedvr",
        "windows" => "ms-settings:windowsupdate",
        "memory_integrity" => "windowsdefender://coreisolation",
        "driver" => match main_gpu().map(|g| g.name.to_uppercase()).unwrap_or_default() {
            name if name.contains("NVIDIA") => "https://www.nvidia.com/drivers",
            name if name.contains("AMD") || name.contains("RADEON") => "https://www.amd.com/support",
            name if name.contains("INTEL") => "https://www.intel.com/content/www/us/en/download-center/home.html",
            _ => "ms-settings:windowsupdate",
        },
        _ => return Err(crate::tr!("Page inconnue", "Unknown page")),
    };
    crate::platform::open_uri(page)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds() {
        assert!(below_best(60, 144));
        assert!(!below_best(143, 144));
        assert!(drive_is_full(10 * GB, 100 * GB));
        assert!(drive_is_full(30 * GB, 1000 * GB));
        assert!(!drive_is_full(60 * GB, 1000 * GB));
        assert!(out_of_support(26100, "Core"));
        assert!(out_of_support(19045, "Professional"));
        assert!(!out_of_support(26100, "Enterprise"));
        assert!(!out_of_support(26200, "Core"));
    }

    #[test]
    fn dates() {
        assert_eq!(driver_date("12-4-2026"), Some((2026, 12, 4)));
        assert_eq!(driver_date("2026-12-04"), None);
        assert_eq!(nvidia_version("32.0.15.9159"), Some((591, 59)));
        assert_eq!(nvidia_version("32.0.16.2124"), Some((621, 24)));
        assert_eq!(nvidia_version("1.2"), None);
        assert_eq!(day_number((1970, 1, 2)), 1);
    }

    #[test]
    fn memory_sticks() {
        let stick = |size: u16, made: u16, now: u16| {
            let mut t = vec![0u8; 0x28];
            (t[0], t[1]) = (17, 0x28);
            t[0x0c..0x0e].copy_from_slice(&size.to_le_bytes());
            t[0x15..0x17].copy_from_slice(&made.to_le_bytes());
            t[0x20..0x22].copy_from_slice(&now.to_le_bytes());
            t.extend(b"DIMM 1\0\0");
            t
        };
        let other = [vec![1u8, 4, 0, 0], vec![0, 0]].concat();
        let tables = [other, stick(16384, 6000, 4800), stick(0, 0, 0)].concat();
        assert_eq!(read_ram(&tables), Ram { sticks: 1, slots: 2, speed: Some((4800, 6000)) });
        assert_eq!(read_ram(&tables[..20]), Ram::default());
        assert_eq!(read_ram(&[17, 2, 0, 0]), Ram::default());
    }

    /// What this PC answers: compare with Windows' own pages.
    #[test]
    #[ignore]
    fn this_pc() {
        println!("screen {:?}", screen_hz());
        println!("integrity {:?}", memory_integrity());
        println!("gpu {:?}", main_gpu().map(|g| (g.name, g.vram_gb, g.driver)));
        println!("ram {:?} wifi {} plan {}", ram_sticks(), on_wifi(), crate::optimizer::power_scheme_id());
        println!("spins c {:?} d {:?}", spins("C:\\"), spins("D:\\"));
        println!("c {:?}", drive_space("C:\\").map(|(f, t)| (f / GB, t / GB)));
    }
}
