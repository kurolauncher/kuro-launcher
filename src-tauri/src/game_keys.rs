//! Clip shortcuts while a game is in front, for what Windows' own shortcuts
//! (RegisterHotKey) can't do: mouse buttons, and games that turn them off.
//!
//! Only the bound keys are looked at, 50 times a second, and only during a
//! game. No hook and nothing taken from the game. Raw Input would wake Kuro at
//! every mouse movement, up to 8000 times a second.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::AppHandle;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};

use crate::capture::Action;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Keys {
    /// Windows' code of the key or mouse button.
    code: i32,
    ctrl: bool,
    alt: bool,
    shift: bool,
}

static BOUND: Mutex<Vec<(Keys, Action)>> = Mutex::new(Vec::new());
static PLAYING: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);

/// A shortcut Windows can't register, only read here.
pub fn is_mouse(shortcut: &str) -> bool {
    matches!(shortcut.rsplit('+').next().map(str::trim), Some("Mouse3" | "Mouse4" | "Mouse5"))
}

fn code(key: &str) -> Option<i32> {
    let key = key.trim().to_ascii_uppercase();
    if let Some(n) = key.strip_prefix('F').and_then(|n| n.parse::<i32>().ok()).filter(|n| (1..=24).contains(n)) {
        return Some(0x6F + n);
    }
    if key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(i32::from(key.as_bytes()[0]));
    }
    Some(match key.as_str() {
        "MOUSE3" => 0x04,
        "MOUSE4" => 0x05,
        "MOUSE5" => 0x06,
        "SPACE" => 0x20,
        "PAGEUP" => 0x21,
        "PAGEDOWN" => 0x22,
        "END" => 0x23,
        "HOME" => 0x24,
        "ARROWLEFT" => 0x25,
        "ARROWUP" => 0x26,
        "ARROWRIGHT" => 0x27,
        "ARROWDOWN" => 0x28,
        "PRINTSCREEN" => 0x2C,
        "INSERT" => 0x2D,
        "DELETE" => 0x2E,
        "PAUSE" => 0x13,
        _ => return None,
    })
}

fn parse(shortcut: &str) -> Option<Keys> {
    let mut keys = Keys { code: 0, ctrl: false, alt: false, shift: false };
    for part in shortcut.split('+') {
        match part.trim().to_ascii_lowercase().as_str() {
            "ctrl" | "control" => keys.ctrl = true,
            "alt" => keys.alt = true,
            "shift" => keys.shift = true,
            _ => keys.code = code(part)?,
        }
    }
    (keys.code != 0).then_some(keys)
}

pub fn bind(shortcuts: &[(&str, Action)]) {
    *BOUND.lock().unwrap_or_else(|e| e.into_inner()) =
        shortcuts.iter().filter_map(|(s, action)| Some((parse(s)?, *action))).collect();
}

fn down(code: i32) -> bool {
    unsafe { GetAsyncKeyState(code) as u16 & 0x8000 != 0 }
}

fn pressed(keys: &Keys) -> bool {
    down(keys.code)
        && down(i32::from(VK_CONTROL.0)) == keys.ctrl
        && down(i32::from(VK_MENU.0)) == keys.alt
        && down(i32::from(VK_SHIFT.0)) == keys.shift
}

/// The game is in front, not a browser where "back" is the same button.
fn game_in_front() -> bool {
    let game = crate::focus_log::game_pids();
    game.is_empty() || crate::focus_log::front_pid().is_some_and(|pid| game.contains(&pid))
}

/// Called by the watcher: watches the keys while `playing`.
pub fn set_playing(app: &AppHandle, playing: bool) {
    PLAYING.store(playing, Ordering::Relaxed);
    if !playing || RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let mut held = [false; 8];
        while PLAYING.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(20));
            let bound = BOUND.lock().unwrap_or_else(|e| e.into_inner()).clone();
            for ((keys, action), was) in bound.iter().zip(held.iter_mut()) {
                let now = pressed(keys);
                if now && !*was && game_in_front() {
                    crate::capture::run_shortcut(&app, *action);
                }
                *was = now;
            }
        }
        RUNNING.store(false, Ordering::SeqCst);
    });
}

/// Windows' shortcut and this one both fire: the second is dropped.
pub fn already_done(action: Action) -> bool {
    static LAST: Mutex<Vec<(Action, Instant)>> = Mutex::new(Vec::new());
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    last.retain(|(_, at)| at.elapsed() < Duration::from_millis(400));
    if last.iter().any(|(a, _)| *a == action) {
        return true;
    }
    last.push((action, Instant::now()));
    false
}

fn elevated(process: HANDLE) -> Option<bool> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let mut info = TOKEN_ELEVATION::default();
        let mut len = 0;
        let read = GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut info).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        );
        let _ = CloseHandle(token);
        read.ok()?;
        Some(info.TokenIsElevated != 0)
    }
}

/// The game in front runs as administrator and Kuro doesn't: Windows hides its
/// keys from Kuro.
pub fn blocked_by_admin_game() -> bool {
    let Some(front) = crate::focus_log::front_pid().filter(|pid| crate::focus_log::game_pids().contains(pid)) else {
        return false;
    };
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, front) else { return false };
        let game = elevated(process);
        let _ = CloseHandle(process);
        game == Some(true) && elevated(GetCurrentProcess()) == Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_shortcuts_of_the_settings() {
        let keys = |code, ctrl, alt, shift| Some(Keys { code, ctrl, alt, shift });
        assert_eq!(parse("F9"), keys(0x78, false, false, false));
        assert_eq!(parse("Ctrl+Shift+S"), keys(0x53, true, false, true));
        assert_eq!(parse("Alt+Mouse5"), keys(0x06, false, true, false));
        assert_eq!(parse("é"), None);
        assert_eq!(parse(""), None);
        assert!(is_mouse("Mouse4") && is_mouse("Ctrl+Mouse3") && !is_mouse("M"));
    }

    #[test]
    fn one_press_one_clip() {
        assert!(!already_done(Action::Clip));
        assert!(already_done(Action::Clip));
        assert!(!already_done(Action::Bookmark));
    }
}
