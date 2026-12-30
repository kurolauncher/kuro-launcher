use std::path::Path;
use std::process::Command;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Suppresses console window creation on Windows; no-op on Unix.
pub fn no_window(cmd: &mut Command) -> &mut Command {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Background helper work (OCR scans while a game runs): idle CPU priority,
/// so it only gets CPU time the game leaves unused. Windows only.
pub fn idle_priority(cmd: &mut Command) -> &mut Command {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const IDLE_PRIORITY_CLASS: u32 = 0x40;
        cmd.creation_flags(CREATE_NO_WINDOW | IDLE_PRIORITY_CLASS);
    }
    cmd
}

/// The replay encoder: below-normal CPU priority, so a game always wins any
/// CPU contention (the encoding itself runs on the GPU's encoder). Windows only.
pub fn below_normal_priority(cmd: &mut Command) -> &mut Command {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x4000;
        cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
    }
    cmd
}

/// Same for the calling thread (in-process OCR). Windows only.
pub fn lower_current_thread_priority() {
    #[cfg(target_os = "windows")]
    unsafe {
        use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_IDLE};
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_IDLE);
    }
}

/// Makes the OS kill `child` when Kuro exits, even on a crash or a forced
/// kill, so a capture ffmpeg never keeps recording in the background. Windows
/// only (Job Object with KILL_ON_JOB_CLOSE, whose handle dies with Kuro).
pub fn tie_to_app_lifetime(child: &std::process::Child) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::io::AsRawHandle;
        use std::sync::OnceLock;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };

        // Stored as an integer: HANDLE is not Sync. Never closed on purpose.
        static JOB: OnceLock<Option<usize>> = OnceLock::new();
        let job = JOB.get_or_init(|| unsafe {
            let job = CreateJobObjectW(None, PCWSTR::null()).ok()?;
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const std::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
            .ok()?;
            Some(job.0 as usize)
        });
        if let Some(job) = *job {
            unsafe {
                let _ = AssignProcessToJobObject(
                    HANDLE(job as *mut std::ffi::c_void),
                    HANDLE(child.as_raw_handle()),
                );
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = child;
}

/// Environment changes that undo an AppImage's own setup for a child process:
/// `None` unsets the variable, `Some` replaces its value. AppRun points
/// LD_LIBRARY_PATH, PYTHONHOME, PATH... at its private mount; entries that were
/// there before it are kept.
#[cfg(any(target_os = "linux", test))]
fn appimage_env_changes(
    vars: impl IntoIterator<Item = (String, String)>,
    appdir: &str,
) -> Vec<(String, Option<String>)> {
    let appdir = appdir.trim_end_matches('/');
    if appdir.is_empty() {
        return Vec::new();
    }
    let inside = |p: &str| p.strip_prefix(appdir).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    vars.into_iter()
        .filter_map(|(key, value)| {
            // Set by the AppImage runtime and its GTK hook, without the mount path.
            if matches!(
                key.as_str(),
                "APPDIR" | "APPIMAGE" | "ARGV0" | "OWD" | "GTK_THEME" | "PYTHONDONTWRITEBYTECODE"
            ) {
                return Some((key, None));
            }
            if !value.split(':').any(inside) {
                return None;
            }
            let kept: Vec<&str> = value.split(':').filter(|p| !p.is_empty() && !inside(p)).collect();
            Some((key, (!kept.is_empty()).then(|| kept.join(":"))))
        })
        .collect()
}

/// Gives a program outside Kuro (Steam, a game, the browser...) the system's
/// environment instead of the AppImage's. Without it, a Steam started by Kuro
/// keeps PYTHONHOME and LD_LIBRARY_PATH for its whole life and Proton games
/// close at once. No-op outside an AppImage.
pub fn host_env(cmd: &mut Command) -> &mut Command {
    #[cfg(target_os = "linux")]
    if let (Some(appdir), Some(_)) = (std::env::var_os("APPDIR"), std::env::var_os("APPIMAGE")) {
        let vars = std::env::vars_os().filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)));
        for (key, value) in appimage_env_changes(vars, &appdir.to_string_lossy()) {
            match value {
                Some(value) => cmd.env(key, value),
                None => cmd.env_remove(key),
            };
        }
    }
    cmd
}

/// Opens a folder in the OS native file manager.
pub fn open_folder(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("explorer.exe");
        cmd.arg(path);
        no_window(&mut cmd);
        cmd.spawn()
            .map_err(|e| crate::tr!("Impossible d'ouvrir le dossier: {e}", "Couldn't open the folder: {e}"))?;
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open folder: {e}"))?;
        return Ok(());
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        host_env(&mut Command::new("xdg-open"))
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open folder: {e}"))?;
        return Ok(());
    }
}

/// Launches a URI or file with the OS default handler.
pub fn open_uri(uri: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // Not `cmd /C start`: cmd treats `&` in URIs (e.g. Epic's
        // `?action=launch&silent=true`) as a command separator.
        let mut cmd = Command::new("rundll32.exe");
        cmd.args(["url.dll,FileProtocolHandler", uri]);
        no_window(&mut cmd);
        cmd.spawn()
            .map_err(|e| crate::tr!("Impossible d'ouvrir {uri}: {e}", "Couldn't open {uri}: {e}"))?;
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(uri)
            .spawn()
            .map_err(|e| format!("Failed to open {uri}: {e}"))?;
        return Ok(());
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        host_env(&mut Command::new("xdg-open"))
            .arg(uri)
            .spawn()
            .map_err(|e| format!("Failed to open {uri}: {e}"))?;
        return Ok(());
    }
}

/// Parses an ISO-8601 timestamp (`2024-05-01T18:22:10.123Z`, optional offset)
/// into Unix seconds. Returns None for anything unparsable.
pub fn parse_iso8601_secs(raw: &str) -> Option<u64> {
    let s = raw.trim();
    let date = s.get(..10)?;
    let mut dp = date.split('-');
    let y: i64 = dp.next()?.parse().ok()?;
    let m: i64 = dp.next()?.parse().ok()?;
    let d: i64 = dp.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let (mut hh, mut mm, mut ss, mut offset_secs) = (0i64, 0i64, 0i64, 0i64);
    if let Some(rest) = s.get(11..) {
        let time = rest.get(..8).unwrap_or("");
        let mut tp = time.split(':');
        hh = tp.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        mm = tp.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        ss = tp.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        // Timezone offset like +02:00 / -0500 after the seconds (and fraction).
        let tail = rest.get(8..).unwrap_or("");
        if let Some(idx) = tail.find(['+', '-']) {
            let sign = if tail.as_bytes()[idx] == b'-' { -1 } else { 1 };
            let digits: String = tail[idx + 1..].chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() >= 4 {
                let oh: i64 = digits[..2].parse().unwrap_or(0);
                let om: i64 = digits[2..4].parse().unwrap_or(0);
                offset_secs = sign * (oh * 3600 + om * 60);
            }
        }
    }
    // Days from civil (Howard Hinnant).
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = if y2 >= 0 { y2 } else { y2 - 399 } / 400;
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + hh * 3600 + mm * 60 + ss - offset_secs;
    u64::try_from(secs).ok()
}

/// The user's home directory.
pub fn home_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "windows")]
    let var = "USERPROFILE";
    #[cfg(not(target_os = "windows"))]
    let var = "HOME";
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
}

/// `$XDG_CONFIG_HOME` or `~/.config` (Linux/macOS-style config root).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn xdg_config_home() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".config")))
}

/// `$XDG_DATA_HOME` or `~/.local/share`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn xdg_data_home() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".local/share")))
}

/// Finds an executable on PATH.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn which(bin: &str) -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(bin))
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appimage_env_is_undone_for_children() {
        let mount = "/tmp/.mount_Kuro-abc";
        let vars = [
            ("PYTHONHOME", "/tmp/.mount_Kuro-abc/usr/"),
            ("LD_LIBRARY_PATH", "/tmp/.mount_Kuro-abc/usr/lib/:/tmp/.mount_Kuro-abc/lib64/:"),
            ("PATH", "/tmp/.mount_Kuro-abc/usr/bin/:/home/me/.local/bin:/usr/bin"),
            ("XDG_DATA_DIRS", "/tmp/.mount_Kuro-abc/usr/share:/usr/share"),
            ("APPIMAGE", "/home/me/Kuro.AppImage"),
            ("GTK_THEME", "Adwaita:light"),
            ("HOME", "/home/me"),
            ("OTHER", "/tmp/.mount_Kuro-abcdef/usr"),
        ];
        let vars = vars.map(|(k, v)| (k.to_string(), v.to_string()));
        let changes = appimage_env_changes(vars.clone(), mount);
        let get = |k: &str| changes.iter().find(|(key, _)| key == k).map(|(_, v)| v.as_deref());
        assert_eq!(get("PYTHONHOME"), Some(None));
        assert_eq!(get("LD_LIBRARY_PATH"), Some(None));
        assert_eq!(get("PATH"), Some(Some("/home/me/.local/bin:/usr/bin")));
        assert_eq!(get("XDG_DATA_DIRS"), Some(Some("/usr/share")));
        assert_eq!(get("APPIMAGE"), Some(None));
        assert_eq!(get("GTK_THEME"), Some(None));
        assert_eq!(get("HOME"), None);
        assert_eq!(get("OTHER"), None);
        assert!(appimage_env_changes(vars, "").is_empty());
    }

    #[test]
    fn a_black_picture_is_not_a_recording() {
        assert!(is_black(&[]));
        assert!(is_black(&[0, 16, 3]));
        assert!(!is_black(&[0, 0, 90]));
    }

    #[test]
    fn iso8601_parsing() {
        assert_eq!(parse_iso8601_secs("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_iso8601_secs("2024-03-01T12:00:00.500Z"), Some(1_709_294_400));
        assert_eq!(parse_iso8601_secs("2024-03-01T14:00:00+02:00"), Some(1_709_294_400));
        assert_eq!(parse_iso8601_secs("2024-03-01"), Some(1_709_251_200));
        assert_eq!(parse_iso8601_secs("garbage"), None);
    }
}

/// Windows executable path hidden in a Wine/Proton process command line, as a unix path.
/// Native processes return `None`; their own exe path is already accurate.
#[cfg(target_os = "linux")]
pub fn wine_exe_hint(pid: u32) -> Option<std::path::PathBuf> {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    for arg in raw.split(|b| *b == 0) {
        let s = String::from_utf8_lossy(arg).to_string();
        if !s.to_ascii_lowercase().ends_with(".exe") {
            continue;
        }
        let unix = if s.len() > 2 && s.as_bytes()[1] == b':' {
            s[2..].replace('\\', "/")
        } else {
            s.replace('\\', "/")
        };
        if unix.starts_with('/') {
            return Some(std::path::PathBuf::from(unix));
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
pub fn wine_exe_hint(_pid: u32) -> Option<std::path::PathBuf> {
    None
}

/// `SteamAppId` exported by Steam into the environment of games it launches (Proton or native).
#[cfg(target_os = "linux")]
pub fn steam_app_id_of(pid: u32) -> Option<String> {
    let raw = std::fs::read(format!("/proc/{pid}/environ")).ok()?;
    raw.split(|b| *b == 0).find_map(|kv| {
        let s = String::from_utf8_lossy(kv);
        s.strip_prefix("SteamAppId=")
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty() && v != "0")
    })
}

#[cfg(not(target_os = "linux"))]
pub fn steam_app_id_of(_pid: u32) -> Option<String> {
    None
}

/// True when `bin` exists in PATH.
pub fn has_tool(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(bin).is_file() || dir.join(format!("{bin}.exe")).is_file()))
        .unwrap_or(false)
}

/// Linux: whether the screen can be filmed. Most Wayland desktops give programs
/// that film through X11 a black picture: one frame is looked at, once.
#[cfg(target_os = "linux")]
fn screen_readable() -> bool {
    static READABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return true;
    }
    let Some(display) = std::env::var("DISPLAY").ok().filter(|d| !d.is_empty()) else { return false };
    *READABLE.get_or_init(|| {
        let mut cmd = Command::new("ffmpeg");
        // Without the pointer, which is drawn over the black picture.
        cmd.args(["-hide_banner", "-loglevel", "error", "-f", "x11grab", "-draw_mouse", "0", "-i", &display])
            .args(["-frames:v", "1", "-vf", "scale=160:-2,format=gray", "-f", "rawvideo", "-"])
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        cmd.output().is_ok_and(|o| !is_black(&o.stdout))
    })
}

#[cfg(any(target_os = "linux", test))]
fn is_black(gray: &[u8]) -> bool {
    gray.iter().all(|p| *p < 24)
}

/// Whether clips can be recorded here (macOS: screenshots only).
pub fn can_record() -> bool {
    #[cfg(target_os = "windows")]
    return true;
    #[cfg(target_os = "linux")]
    return screen_readable();
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    false
}

/// What this OS/machine can actually do, so the UI only offers working features.
#[derive(serde::Serialize)]
pub struct PlatformInfo {
    pub os: &'static str,
    /// Game sources that can be detected here (always includes steam and local).
    pub launchers: Vec<&'static str>,
    pub hyperboost: bool,
    pub directx: bool,
    pub windows_game_mode: bool,
    pub game_dvr: bool,
    pub mouse_accel: bool,
    pub power_profile: bool,
    pub ram_trim: bool,
    pub eco_qos: bool,
    pub cpu_sets: bool,
    pub replay_capture: bool,
    pub ffmpeg: bool,
    pub ocr: bool,
    pub screenshot: bool,
    pub system_audio_capture: bool,
}

pub fn platform_info() -> PlatformInfo {
    let ffmpeg = has_tool("ffmpeg");

    #[cfg(target_os = "windows")]
    {
        return PlatformInfo {
            os: "windows",
            launchers: vec!["steam", "epic", "riot", "battlenet", "ubisoft", "ea", "rockstar", "recomp", "gog", "xbox", "roblox", "hoyo", "kurogames", "retrac", "amazon", "itch", "humble", "wargaming", "plarium", "legacygames", "battlestate", "local"],
            hyperboost: true,
            directx: true,
            windows_game_mode: true,
            game_dvr: true,
            mouse_accel: true,
            power_profile: true,
            ram_trim: true,
            eco_qos: true,
            cpu_sets: true,
            replay_capture: ffmpeg,
            ffmpeg,
            ocr: true,
            screenshot: ffmpeg,
            system_audio_capture: true,
        };
    }

    #[cfg(target_os = "linux")]
    {
        return PlatformInfo {
            os: "linux",
            launchers: vec!["steam", "epic", "gog", "recomp", "roblox", "hoyo", "kurogames", "cartridges", "local"],
            hyperboost: true,
            directx: false,
            windows_game_mode: false,
            game_dvr: false,
            mouse_accel: has_tool("gsettings"),
            power_profile: has_tool("powerprofilesctl"),
            ram_trim: unsafe { libc::geteuid() } == 0,
            eco_qos: true,
            cpu_sets: true,
            replay_capture: ffmpeg && can_record(),
            ffmpeg,
            ocr: has_tool("tesseract"),
            screenshot: ffmpeg || has_tool("grim") || has_tool("spectacle") || has_tool("gnome-screenshot"),
            system_audio_capture: has_tool("pactl"),
        };
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        PlatformInfo {
            os: "macos",
            launchers: vec!["steam", "epic", "recomp", "roblox", "local"],
            hyperboost: false,
            directx: false,
            windows_game_mode: false,
            game_dvr: false,
            mouse_accel: false,
            power_profile: false,
            ram_trim: false,
            eco_qos: false,
            cpu_sets: false,
            replay_capture: false,
            ffmpeg,
            ocr: has_tool("tesseract"),
            screenshot: true,
            system_audio_capture: false,
        }
    }
}

/// Package named in the output of `dpkg -S <path>`: "kuro: /usr/bin/Kuro"
/// ("kuro:amd64: …" for multi-arch ones).
#[cfg(target_os = "linux")]
fn dpkg_owner(output: &str, path: &str) -> Option<String> {
    let line = output.lines().find(|l| l.ends_with(&format!(": {path}")) && !l.starts_with("diversion "))?;
    let owner = line.strip_suffix(&format!(": {path}"))?.split(',').next()?.trim();
    (!owner.is_empty()).then(|| owner.to_string())
}

/// Command (without root) that removes the system package owning `exe`, if any.
#[cfg(target_os = "linux")]
fn package_removal(exe: &std::path::Path) -> Option<Vec<String>> {
    let path = exe.to_string_lossy().to_string();
    let query = |bin: &str, args: &[&str]| {
        let out = Command::new(bin).args(args).arg(&path).output().ok()?;
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (out.status.success() && !text.is_empty()).then_some(text)
    };
    let cmd = |parts: &[&str]| Some(parts.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    if let Some(pkg) = query("dpkg", &["-S"]).and_then(|o| dpkg_owner(&o, &path)) {
        return cmd(&["dpkg", "-r", &pkg]);
    }
    if let Some(pkg) = query("rpm", &["-qf", "--qf", "%{NAME}"]) {
        return cmd(&["rpm", "-e", &pkg]);
    }
    if let Some(pkg) = query("pacman", &["-Qqo"]) {
        return cmd(&["pacman", "-R", "--noconfirm", &pkg]);
    }
    None
}

/// Removes the installed Kuro: its package (.deb, .rpm, pacman; the system asks
/// for the password), the AppImage file, or the plain binary.
#[cfg(target_os = "linux")]
pub fn remove_installed_app() -> Result<(), String> {
    // An AppImage runs from a read-only mount: the file itself is in $APPIMAGE.
    let file = match std::env::var_os("APPIMAGE") {
        Some(image) => std::path::PathBuf::from(image),
        None => std::env::current_exe().map_err(|e| e.to_string())?,
    };
    if let Some(args) = package_removal(&file) {
        let cmd = args.join(" ");
        if !has_tool("pkexec") {
            return Err(crate::tr!(
                "pkexec introuvable : lance « sudo {cmd} »",
                "pkexec not found: run \"sudo {cmd}\""
            ));
        }
        let out = Command::new("pkexec")
            .args(&args)
            .output()
            .map_err(|e| crate::tr!("Désinstallation impossible : {e}", "Couldn't start the uninstall: {e}"))?;
        // 126: the password prompt was closed; 127: not authorized.
        return match out.status.code() {
            Some(0) => Ok(()),
            Some(126 | 127) => Err(crate::tr!("Désinstallation annulée", "Uninstall canceled")),
            _ => Err(crate::tr!("Échec : lance « sudo {cmd} »", "Uninstall failed: run \"sudo {cmd}\"")),
        };
    }
    let shown = file.display().to_string();
    std::fs::remove_file(&file)
        .map_err(|e| crate::tr!("Impossible de supprimer {shown} : {e}", "Couldn't delete {shown}: {e}"))
}

/// Installs ffmpeg with the system package manager (winget on Windows, Homebrew on
/// macOS, pkexec + the distro's manager on Linux). Ok(true) when Kuro must restart
/// to see it, since the new PATH entry doesn't reach a running process.
pub fn install_ffmpeg() -> Result<bool, String> {
    if has_tool("ffmpeg") {
        return Ok(false);
    }

    #[cfg(target_os = "windows")]
    let (mut cmd, restart) = {
        let mut c = Command::new("winget");
        c.args(["install", "-e", "--id", "Gyan.FFmpeg", "--accept-source-agreements", "--accept-package-agreements"]);
        no_window(&mut c);
        (c, true)
    };

    #[cfg(target_os = "macos")]
    let (mut cmd, restart) = {
        let mut c = Command::new("brew");
        c.args(["install", "ffmpeg"]);
        (c, false)
    };

    #[cfg(target_os = "linux")]
    let (mut cmd, restart) = {
        let args: &[&str] = if has_tool("pacman") {
            &["pacman", "-S", "--needed", "--noconfirm", "ffmpeg"]
        } else if has_tool("apt-get") {
            &["apt-get", "install", "-y", "ffmpeg"]
        } else if has_tool("dnf") {
            &["dnf", "install", "-y", "ffmpeg"]
        } else if has_tool("zypper") {
            &["zypper", "--non-interactive", "install", "ffmpeg"]
        } else {
            return Err(crate::tr!(
                "Gestionnaire de paquets inconnu : installe ffmpeg manuellement",
                "Unknown package manager: install ffmpeg manually"
            ));
        };
        if !has_tool("pkexec") {
            let cmd = args.join(" ");
            return Err(crate::tr!(
                "pkexec introuvable : lance « sudo {cmd} »",
                "pkexec not found: run \"sudo {cmd}\""
            ));
        }
        let mut c = Command::new("pkexec");
        c.args(args);
        (c, false)
    };

    let out = cmd
        .output()
        .map_err(|e| crate::tr!("Installation impossible : {e}", "Couldn't start the install: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let last = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
        return Err(crate::tr!("Échec de l'installation de ffmpeg : {last}", "ffmpeg install failed: {last}"));
    }
    Ok(restart || !has_tool("ffmpeg"))
}

#[cfg(all(test, target_os = "linux"))]
mod uninstall_tests {
    use super::*;

    #[test]
    fn finds_the_package_that_owns_the_app() {
        let path = "/usr/bin/Kuro";
        assert_eq!(dpkg_owner("kuro: /usr/bin/Kuro\n", path).as_deref(), Some("kuro"));
        assert_eq!(dpkg_owner("kuro:amd64: /usr/bin/Kuro\n", path).as_deref(), Some("kuro:amd64"));
        assert_eq!(dpkg_owner("diversion by x from: /usr/bin/Kuro\nkuro: /usr/bin/Kuro\n", path).as_deref(), Some("kuro"));
        assert_eq!(dpkg_owner("other: /usr/bin/Kuro-old\n", path), None);
        assert_eq!(package_removal(std::path::Path::new("/nonexistent/Kuro")), None);
    }
}

/// Sends a file to the recycle bin, where the player can still restore it.
#[cfg(target_os = "windows")]
pub fn move_to_trash(path: &std::path::Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{
        SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING,
        FO_DELETE, SHFILEOPSTRUCTW,
    };
    // The shell doesn't take the \\?\ prefix that canonicalize() adds.
    let raw = path.to_string_lossy();
    let clean = match raw.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => raw.strip_prefix(r"\\?\").unwrap_or(&raw).to_string(),
    };
    // A list of paths, closed by an empty one: two zeros at the end.
    let from: Vec<u16> = std::ffi::OsStr::new(&clean).encode_wide().chain([0, 0]).collect();
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        // WANTNUKEWARNING: Windows asks first when the drive has no recycle bin.
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_WANTNUKEWARNING).0 as u16,
        ..Default::default()
    };
    let code = unsafe { SHFileOperationW(&mut op) };
    if code == 0 && !op.fAnyOperationsAborted.as_bool() && !path.exists() {
        Ok(())
    } else {
        Err(crate::tr!("Suppression impossible (code {code})", "Couldn't delete the file (code {code})"))
    }
}

/// Sends a file to the trash, where the player can still restore it.
#[cfg(not(target_os = "windows"))]
pub fn move_to_trash(path: &std::path::Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut cmd = Command::new("osascript");
        cmd.args([
            "-e",
            "on run argv",
            "-e",
            "tell application \"Finder\" to delete (POSIX file (item 1 of argv) as alias)",
            "-e",
            "end run",
        ]);
        cmd
    };
    #[cfg(not(target_os = "macos"))]
    let mut cmd = {
        let mut cmd = Command::new("gio");
        cmd.arg("trash");
        cmd
    };
    match cmd.arg(path).output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => {
            let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(crate::tr!("Suppression impossible : {why}", "Couldn't delete the file: {why}"))
        }
        Err(e) => Err(crate::tr!("Suppression impossible : {e}", "Couldn't delete the file: {e}")),
    }
}

#[cfg(all(test, target_os = "windows"))]
mod trash_tests {
    #[test]
    fn a_file_goes_to_the_recycle_bin() {
        let file = std::env::temp_dir().join(format!("kuro-trash-test-{}.txt", std::process::id()));
        std::fs::write(&file, b"kuro").unwrap();
        super::move_to_trash(&std::fs::canonicalize(&file).unwrap()).unwrap();
        assert!(!file.exists());
    }
}
