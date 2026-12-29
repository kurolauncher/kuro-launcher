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

/// Windows and the games' drives.
fn drives(app: &AppHandle) -> BTreeSet<String> {
    let system = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let games = crate::commands::get_games_cached(app);
    games
        .iter()
        .filter_map(|g| g.install_dir.as_deref())
        .chain([system.as_str()])
        .filter(|d| d.as_bytes().get(1) == Some(&b':'))
        .map(|d| format!("{}:\\", d[..1].to_ascii_uppercase()))
        .collect()
}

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

    let spaces: Vec<(String, u64, u64)> =
        drives(&app).into_iter().filter_map(|d| drive_space(&d).map(|(f, t)| (d, f, t))).collect();
    if let Some((drive, free, _)) = spaces.iter().min_by_key(|(_, f, t)| (!drive_is_full(*f, *t), *f)) {
        let full = spaces.iter().any(|(_, f, t)| drive_is_full(*f, *t));
        out.push(item("disk", full, format!("{}/{}", drive.trim_end_matches('\\'), free / GB)));
    }

    let running = crate::proc_scan::processes();
    let recorders: BTreeSet<&str> =
        RECORDERS.iter().filter(|(exe, _)| running.iter().any(|p| p.name == *exe)).map(|(_, label)| *label).collect();
    out.push(item("recorders", !recorders.is_empty(), recorders.into_iter().collect::<Vec<_>>().join(", ")));

    if crate::optimizer::on_battery() {
        out.push(item("battery", true, ""));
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

/// Opens the Windows page of one line.
#[tauri::command]
pub fn open_health_page(id: String) -> Result<(), String> {
    let page = match id.as_str() {
        "screen" => "ms-settings:display-advanced",
        "game_mode" => "ms-settings:gaming-gamemode",
        "windowed" => "ms-settings:display-advancedgraphics",
        "disk" => "ms-settings:storagesense",
        "battery" => "ms-settings:powersleep",
        "windows" => "ms-settings:windowsupdate",
        "memory_integrity" => "windowsdefender://coreisolation",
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

    /// What this PC answers: compare with Windows' own pages.
    #[test]
    #[ignore]
    fn this_pc() {
        println!("screen {:?}", screen_hz());
        println!("integrity {:?}", memory_integrity());
        println!("c {:?}", drive_space("C:\\").map(|(f, t)| (f / GB, t / GB)));
    }
}
