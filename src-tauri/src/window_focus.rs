//! "Back to game": brings the window of a running game to the front.
//!
//! Windows raises the game's largest window. Linux asks the compositor (niri,
//! Sway, Hyprland) or X11 through xdotool. macOS reopens the running app.

use std::collections::HashSet;

/// A window as the compositor lists it.
#[cfg(target_os = "linux")]
struct Win {
    id: String,
    class: String,
    pid: u32,
}

/// The game's window: by process, else by the class Steam gives Proton games
/// (XWayland windows can report the process of the X server).
#[cfg(target_os = "linux")]
fn find<'a>(windows: &'a [Win], pids: &HashSet<u32>, steam_appid: Option<&str>) -> Option<&'a Win> {
    let class = steam_appid.map(|id| format!("steam_app_{id}"));
    windows
        .iter()
        .find(|w| pids.contains(&w.pid))
        .or_else(|| windows.iter().find(|w| class.as_deref().is_some_and(|c| w.class.eq_ignore_ascii_case(c))))
}

/// Raises the window of one of `pids`. False when no window was found.
#[cfg(target_os = "linux")]
pub fn focus(pids: &HashSet<u32>, steam_appid: Option<&str>) -> bool {
    use serde_json::Value;

    fn run(bin: &str, args: &[&str]) -> Option<String> {
        let out = std::process::Command::new(bin)
            .args(args)
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
    let env = |k: &str| std::env::var_os(k).is_some();
    let json = |bin: &str, args: &[&str]| run(bin, args).and_then(|s| serde_json::from_str::<Value>(&s).ok());

    if env("NIRI_SOCKET") {
        let list = json("niri", &["msg", "--json", "windows"]).map(|v| niri_windows(&v)).unwrap_or_default();
        return find(&list, pids, steam_appid)
            .is_some_and(|w| run("niri", &["msg", "action", "focus-window", "--id", &w.id]).is_some());
    }
    if env("SWAYSOCK") {
        let mut list = Vec::new();
        if let Some(tree) = json("swaymsg", &["-t", "get_tree", "-r"]) {
            sway_windows(&tree, &mut list);
        }
        return find(&list, pids, steam_appid)
            .is_some_and(|w| run("swaymsg", &[&format!("[con_id={}] focus", w.id)]).is_some());
    }
    if env("HYPRLAND_INSTANCE_SIGNATURE") {
        let list = json("hyprctl", &["clients", "-j"]).map(|v| hypr_windows(&v)).unwrap_or_default();
        return find(&list, pids, steam_appid)
            .is_some_and(|w| run("hyprctl", &["dispatch", "focuswindow", &format!("address:{}", w.id)]).is_some());
    }

    // X11, or a game under XWayland on another desktop.
    let search = |args: &[&str]| run("xdotool", args).and_then(|s| s.lines().last().map(str::to_string)).filter(|s| !s.is_empty());
    let window = pids
        .iter()
        .find_map(|pid| search(&["search", "--onlyvisible", "--pid", &pid.to_string()]))
        .or_else(|| steam_appid.and_then(|id| search(&["search", "--onlyvisible", "--class", &format!("^steam_app_{id}$")])));
    window.is_some_and(|id| run("xdotool", &["windowactivate", &id]).is_some())
}

#[cfg(target_os = "linux")]
fn niri_windows(v: &serde_json::Value) -> Vec<Win> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| {
            Some(Win {
                id: w["id"].as_u64()?.to_string(),
                class: w["app_id"].as_str().unwrap_or_default().to_string(),
                pid: w["pid"].as_u64().unwrap_or(0) as u32,
            })
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn hypr_windows(v: &serde_json::Value) -> Vec<Win> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| {
            Some(Win {
                id: w["address"].as_str()?.to_string(),
                class: w["class"].as_str().unwrap_or_default().to_string(),
                pid: w["pid"].as_u64().unwrap_or(0) as u32,
            })
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn sway_windows(node: &serde_json::Value, out: &mut Vec<Win>) {
    if let (Some(id), Some(pid)) = (node["id"].as_u64(), node["pid"].as_u64()) {
        let class = node["app_id"].as_str().or_else(|| node["window_properties"]["class"].as_str());
        out.push(Win { id: id.to_string(), class: class.unwrap_or_default().to_string(), pid: pid as u32 });
    }
    for key in ["nodes", "floating_nodes"] {
        for child in node[key].as_array().into_iter().flatten() {
            sway_windows(child, out);
        }
    }
}

/// Raises the largest visible window of `pids`. False when there is none.
#[cfg(target_os = "windows")]
pub fn focus(pids: &HashSet<u32>, _steam_appid: Option<&str>) -> bool {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowPlacement, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow,
        SW_RESTORE, WINDOWPLACEMENT,
    };

    struct Search<'a> {
        pids: &'a HashSet<u32>,
        best: Option<(HWND, i64)>,
    }
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        // The pointer is `search` below, alive for the whole EnumWindows call.
        let search = unsafe { &mut *(data.0 as *mut Search) };
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if !search.pids.contains(&pid) || !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return true.into();
        }
        // The restored size: a minimized window has none on screen.
        let mut place = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        if unsafe { GetWindowPlacement(hwnd, &mut place) }.is_ok() {
            let r = place.rcNormalPosition;
            let area = i64::from(r.right - r.left) * i64::from(r.bottom - r.top);
            if area > 0 && search.best.is_none_or(|(_, a)| area > a) {
                search.best = Some((hwnd, area));
            }
        }
        true.into()
    }

    let mut search = Search { pids, best: None };
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM(&mut search as *mut Search as isize));
        let Some((hwnd, _)) = search.best else { return false };
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd).as_bool()
    }
}

/// `open` on the bundle of a running app brings it to the front.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn focus(pids: &HashSet<u32>, _steam_appid: Option<&str>) -> bool {
    crate::proc_scan::processes()
        .iter()
        .filter(|p| pids.contains(&p.pid))
        .filter_map(|p| p.exe.as_ref()?.ancestors().find(|a| a.extension().is_some_and(|e| e == "app")).map(|a| a.to_path_buf()))
        .any(|bundle| std::process::Command::new("open").arg(bundle).status().is_ok_and(|s| s.success()))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn finds_the_game_window_by_process_or_steam_class() {
        let niri = serde_json::json!([
            {"id": 86, "title": "Terminal", "app_id": "kitty", "pid": 10},
            {"id": 90, "title": "Game", "app_id": "steam_app_730", "pid": 20},
        ]);
        let list = niri_windows(&niri);
        let id = |pids: &[u32], app: Option<&str>| find(&list, &pids.iter().copied().collect(), app).map(|w| w.id.clone());
        assert_eq!(id(&[10], None).as_deref(), Some("86"));
        assert_eq!(id(&[999], Some("730")).as_deref(), Some("90"));
        assert_eq!(id(&[999], Some("73")), None);

        let mut sway = Vec::new();
        sway_windows(
            &serde_json::json!({"id": 1, "nodes": [{"id": 2, "nodes": [
                {"id": 3, "pid": 30, "app_id": null, "window_properties": {"class": "steam_app_570"}}
            ], "floating_nodes": [{"id": 4, "pid": 40, "app_id": "mpv"}]}]}),
            &mut sway,
        );
        assert_eq!(find(&sway, &HashSet::new(), Some("570")).map(|w| w.id.as_str()), Some("3"));
        assert_eq!(find(&sway, &HashSet::from([40]), None).map(|w| w.id.as_str()), Some("4"));

        let hypr = hypr_windows(&serde_json::json!([{"address": "0x55", "class": "game", "pid": 50}]));
        assert_eq!(find(&hypr, &HashSet::from([50]), None).map(|w| w.id.as_str()), Some("0x55"));
    }
}
