//! The launch screen: from PLAY until the game shows up, Kuro stays in front,
//! full screen, so that the stores load behind it. It steps aside as soon as
//! the game has a window that answers, when a store needs the player (sign-in, question,
//! update), or when the player goes elsewhere.
//!
//! Only windows are looked at, and only their size and process: nothing is
//! read from, or done to, the game.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::proc_scan::ProcLite;

const EVERY: Duration = Duration::from_millis(250);
/// A store that shows a window of its own for that long wants something.
const CLIENT_AFTER: Duration = Duration::from_secs(20);
/// The same when the store itself had to start first.
const CLIENT_AFTER_COLD: Duration = Duration::from_secs(40);
/// Many games open their window at once, then load for ten seconds or more
/// with nothing in it: Windows gets no answer from it meanwhile. The game is
/// there once the same window has answered for that long without a break.
const READY_STAYS: Duration = Duration::from_secs(2);
/// A smaller window (Minecraft, a game's own launcher) counts once it stays:
/// it can also be the picture shown while the game loads.
const SMALL_STAYS: Duration = Duration::from_secs(8);
const AWAY_STAYS: Duration = Duration::from_secs(1);
const NO_GAME: Duration = Duration::from_secs(90);
const NO_WINDOW: Duration = Duration::from_secs(180);

/// Only the last PLAY has the screen.
static CURRENT: AtomicU64 = AtomicU64::new(0);
static CANCEL: AtomicBool = AtomicBool::new(false);
static GIVE_WAY: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Serialize)]
struct Stage<'a> {
    id: &'a str,
    /// "waiting", "client" (the store is in front), "starting" (the game is there), "done".
    phase: &'a str,
    /// The store the game goes through.
    launcher: Option<&'a str>,
}

struct Win {
    pid: u32,
    handle: isize,
    width: i32,
    height: i32,
}

#[derive(Default)]
struct Seen {
    elapsed: Duration,
    game_running: bool,
    /// How long the game's window has been there and answering.
    big_window: Duration,
    /// The same for a smaller window of the game.
    small_window: Duration,
    /// A window the store opened since PLAY.
    client_window: bool,
    /// How long the player has been in another program.
    away: Duration,
}

#[derive(Debug, PartialEq)]
enum Step {
    Wait,
    ShowClient,
    Game,
    Leave,
}

struct Rules {
    /// Riot: the client is shown as soon as it has a window.
    client_first: bool,
    client_after: Duration,
}

fn step(s: &Seen, rules: &Rules, client_shown: bool) -> Step {
    if s.big_window >= READY_STAYS || s.small_window >= SMALL_STAYS {
        return Step::Game;
    }
    if s.away >= AWAY_STAYS || s.elapsed >= NO_WINDOW || (s.elapsed >= NO_GAME && !s.game_running) {
        return Step::Leave;
    }
    let due = rules.client_first || (s.elapsed >= rules.client_after && !s.game_running);
    if !client_shown && s.client_window && due {
        return Step::ShowClient;
    }
    Step::Wait
}

/// The store's own window can be drawn by a helper process.
fn is_client(source: &str, p: &ProcLite) -> bool {
    crate::launcher_close::store_key(p) == Some(source)
        || match source {
            "steam" => p.name == "steamwebhelper.exe",
            "epic" => p.name == "epicwebhelper.exe",
            "ubisoft" => p.name == "uplaywebcore.exe",
            "rockstar" => p.name == "socialclubhelper.exe",
            _ => false,
        }
}

#[cfg(target_os = "windows")]
fn windows() -> Vec<Win> {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    };
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        // The pointer is `found` below, alive for the whole EnumWindows call.
        let found = unsafe { &mut *(data.0 as *mut Vec<Win>) };
        unsafe {
            if IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() {
                let (mut pid, mut r) = (0u32, RECT::default());
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                if GetWindowRect(hwnd, &mut r).is_ok() {
                    found.push(Win { pid, handle: hwnd.0 as isize, width: r.right - r.left, height: r.bottom - r.top });
                }
            }
        }
        true.into()
    }
    let mut found: Vec<Win> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM(&mut found as *mut Vec<Win> as isize));
    }
    found
}

#[cfg(not(target_os = "windows"))]
fn windows() -> Vec<Win> {
    Vec::new()
}

/// Windows' own "is this window responding?" question: an empty message.
#[cfg(target_os = "windows")]
fn answers(handle: isize) -> bool {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_NULL};
    unsafe { SendMessageTimeoutW(HWND(handle as *mut _), WM_NULL, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 150, None) }.0 != 0
}

#[cfg(not(target_os = "windows"))]
fn answers(_handle: isize) -> bool {
    true
}

/// Since when the same window has been there, answering every time.
#[derive(Default)]
struct Steady(Option<(isize, Instant)>);

impl Steady {
    fn see(&mut self, window: Option<isize>) -> Duration {
        match (window, self.0) {
            (Some(w), Some((known, since))) if w == known => since.elapsed(),
            (w, _) => {
                self.0 = w.map(|w| (w, Instant::now()));
                Duration::ZERO
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn front() -> Option<u32> {
    crate::focus_log::front_pid()
}

#[cfg(not(target_os = "windows"))]
fn front() -> Option<u32> {
    None
}

/// How long ago the player last touched the keyboard or the mouse.
#[cfg(target_os = "windows")]
fn hands_off() -> Duration {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut last = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    if !unsafe { GetLastInputInfo(&mut last) }.as_bool() {
        return Duration::ZERO;
    }
    Duration::from_millis(u64::from(unsafe { GetTickCount() }.wrapping_sub(last.dwTime)))
}

#[cfg(not(target_os = "windows"))]
fn hands_off() -> Duration {
    Duration::ZERO
}

/// Another program in front only counts when the player went there: windows
/// also come up by themselves. And over a game that loads without answering,
/// Windows puts a copy of its window, which belongs to dwm.exe.
fn went_elsewhere(front: &str, already_open: bool, hands_off: Duration) -> bool {
    already_open && front != "dwm.exe" && hands_off < Duration::from_secs(2)
}

/// Out of the game's way. macOS can't minimize a full screen window: Kuro is
/// hidden there, its Dock icon brings it back.
pub fn step_aside(window: &tauri::WebviewWindow) {
    #[cfg(target_os = "macos")]
    let _ = window.app_handle().hide();
    #[cfg(not(target_os = "macos"))]
    let _ = window.minimize();
}

/// The launcher is about to be shown by something else (see launch_follow.rs).
pub fn give_way() {
    GIVE_WAY.store(true, Ordering::Relaxed);
}

/// The player closed the launch screen, or the game could not be started.
pub fn cancel() {
    CANCEL.store(true, Ordering::Relaxed);
}

/// Before the game is asked for: what is open now was not opened by it.
pub fn begin(app: &AppHandle, id: &str, source: &str) {
    let turn = CURRENT.fetch_add(1, Ordering::Relaxed) + 1;
    // Retrac is its own launcher, always used by hand.
    if source == "retrac" || crate::commands::collect_running_games_and_pids(app).0.iter().any(|g| g == id) {
        return;
    }
    let Some(window) = app.get_webview_window("main") else { return };
    CANCEL.store(false, Ordering::Relaxed);
    GIVE_WAY.store(false, Ordering::Relaxed);

    let since = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let store_open = crate::proc_scan::processes().iter().any(|p| is_client(source, p));
    let before: HashSet<isize> = windows().iter().map(|w| w.handle).collect();
    let rules = Rules {
        client_first: source == "riot",
        client_after: if store_open { CLIENT_AFTER } else { CLIENT_AFTER_COLD },
    };
    let launcher = crate::launcher_close::store_label(source);
    let was_full = window.is_fullscreen().unwrap_or(false);
    let (app, id, source) = (app.clone(), id.to_string(), source.to_string());
    std::thread::spawn(move || {
        let tell = |phase: &str| {
            let _ = app.emit("launch-stage", Stage { id: &id, phase, launcher });
        };
        tell("waiting");
        crate::tray::show_main(&app);
        if !was_full {
            // macOS: its own full screen is a space apart, and leaving it puts
            // Kuro back over the game. Elsewhere this is the usual full screen.
            let _ = window.set_simple_fullscreen(true);
        }
        #[cfg(target_os = "windows")]
        if !rules.client_first {
            let _ = window.set_always_on_top(true);
        }

        let started = Instant::now();
        let me = std::process::id();
        let mut client_shown = false;
        let (mut away_since, mut process_since) = (None::<Instant>, None::<Instant>);
        let (mut big, mut small) = (Steady::default(), Steady::default());
        let mut had_front = false;
        let mut game: HashSet<u32> = HashSet::new();
        let mut looked: Option<Instant> = None;
        let end = loop {
            std::thread::sleep(EVERY);
            if CURRENT.load(Ordering::Relaxed) != turn {
                // Another game was started: its own launch has the window now.
                return;
            }
            if CANCEL.load(Ordering::Relaxed) {
                break Step::Leave;
            }
            let procs = crate::proc_scan::processes();
            if looked.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
                looked = Some(Instant::now());
                let (ids, pids) = crate::commands::collect_running_games_and_pids(&app);
                if ids.contains(&id) {
                    // Not the other games that were open already.
                    let new: HashSet<u32> =
                        procs.iter().filter(|p| p.start_time + 2 >= since).map(|p| p.pid).collect();
                    game = pids.into_iter().filter(|p| new.contains(p)).collect();
                } else {
                    game.clear();
                }
            }
            if game.is_empty() {
                process_since = None;
            } else {
                process_since.get_or_insert_with(Instant::now);
            }
            let clients: HashSet<u32> = procs.iter().filter(|p| is_client(&source, p)).map(|p| p.pid).collect();
            let open = windows();
            // The largest window of the game, as long as it answers.
            let shown = open
                .iter()
                .filter(|w| game.contains(&w.pid) && !clients.contains(&w.pid) && w.width >= 600 && w.height >= 400)
                .max_by_key(|w| i64::from(w.width) * i64::from(w.height))
                .filter(|w| answers(w.handle));
            let small_window = small.see(shown.map(|w| w.handle));
            let big_window = big.see(shown.filter(|w| w.width >= 960 && w.height >= 540).map(|w| w.handle));
            let front = front();
            had_front |= front == Some(me);
            let elsewhere = had_front
                && front.is_some_and(|f| {
                    f != me
                        && !clients.contains(&f)
                        && !game.contains(&f)
                        && procs
                            .iter()
                            .find(|p| p.pid == f)
                            // Once there, the player may well sit still.
                            .is_some_and(|p| {
                                let hands_off = if away_since.is_some() { Duration::ZERO } else { hands_off() };
                                went_elsewhere(&p.name, p.start_time + 2 < since, hands_off)
                            })
                });
            if elsewhere {
                away_since.get_or_insert_with(Instant::now);
            } else {
                away_since = None;
            }
            let lasting = |t: Option<Instant>| t.map(|t| t.elapsed()).unwrap_or_default();
            let seen = Seen {
                elapsed: started.elapsed(),
                game_running: !game.is_empty(),
                // Elsewhere than on Windows, windows aren't listed: the process says it.
                big_window: if cfg!(target_os = "windows") { big_window } else { lasting(process_since) },
                small_window,
                client_window: open.iter().any(|w| {
                    clients.contains(&w.pid)
                        && w.width >= 380
                        && w.height >= 200
                        && (rules.client_first || !before.contains(&w.handle))
                }),
                away: lasting(away_since),
            };
            let asked = GIVE_WAY.swap(false, Ordering::Relaxed);
            match step(&seen, &rules, client_shown) {
                Step::Wait if !asked => {}
                Step::Wait | Step::ShowClient => {
                    client_shown = true;
                    let _ = window.set_always_on_top(false);
                    crate::window_focus::focus(&clients, None);
                    tell("client");
                }
                last => break last,
            }
        };

        let started_well = end == Step::Game;
        tell(if started_well { "starting" } else { "done" });
        let _ = window.set_always_on_top(false);
        if started_well {
            crate::window_focus::focus(&game, (source == "steam").then_some(id.as_str()));
            // Kuro goes back to its size once it is out of sight.
            std::thread::sleep(Duration::from_millis(1200));
            if CURRENT.load(Ordering::Relaxed) != turn {
                return;
            }
        }
        if !was_full {
            let _ = window.set_simple_fullscreen(false);
        }
        if started_well {
            tell("done");
            if crate::storage::load_settings(&app).minimize_on_launch {
                step_aside(&window);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: fn(u64) -> Duration = Duration::from_secs;

    #[test]
    fn the_game_takes_the_screen_as_soon_as_it_has_a_window() {
        let rules = Rules { client_first: false, client_after: CLIENT_AFTER };
        let mut s = Seen { elapsed: S(5), game_running: true, ..Default::default() };
        assert_eq!(step(&s, &rules, false), Step::Wait, "no window yet");
        s.small_window = S(4);
        assert_eq!(step(&s, &rules, false), Step::Wait, "a splash screen");
        s.small_window = S(8);
        assert_eq!(step(&s, &rules, false), Step::Game);
        s = Seen { big_window: S(1), ..Default::default() };
        assert_eq!(step(&s, &rules, false), Step::Wait, "it may still be loading");
        s.big_window = S(2);
        assert_eq!(step(&s, &rules, false), Step::Game);
    }

    #[test]
    fn only_the_player_goes_elsewhere() {
        assert!(went_elsewhere("chrome.exe", true, Duration::ZERO));
        assert!(!went_elsewhere("chrome.exe", true, S(30)), "it came up by itself");
        assert!(!went_elsewhere("chrome.exe", false, Duration::ZERO), "opened by the launch");
        assert!(!went_elsewhere("dwm.exe", true, Duration::ZERO), "the game is loading");
    }

    #[test]
    fn a_window_that_stops_answering_starts_over() {
        let mut steady = Steady::default();
        let pause = || std::thread::sleep(Duration::from_millis(20));
        steady.see(Some(1));
        pause();
        assert!(steady.see(Some(1)) >= Duration::from_millis(20));
        assert_eq!(steady.see(None), Duration::ZERO, "loading");
        pause();
        assert_eq!(steady.see(Some(1)), Duration::ZERO);
        pause();
        assert_eq!(steady.see(Some(2)), Duration::ZERO, "another window");
    }

    #[test]
    fn a_store_stays_behind_unless_it_waits_for_the_player() {
        let rules = Rules { client_first: false, client_after: CLIENT_AFTER };
        let mut s = Seen { elapsed: S(5), client_window: true, ..Default::default() };
        assert_eq!(step(&s, &rules, false), Step::Wait);
        s.elapsed = S(20);
        assert_eq!(step(&s, &rules, false), Step::ShowClient);
        assert_eq!(step(&s, &rules, true), Step::Wait, "shown once");
        s.game_running = true;
        assert_eq!(step(&s, &rules, false), Step::Wait, "the game is loading");
        // Riot has no other way in: its client comes first.
        let riot = Rules { client_first: true, client_after: CLIENT_AFTER };
        assert_eq!(step(&Seen { client_window: true, ..Default::default() }, &riot, false), Step::ShowClient);
    }

    #[test]
    fn the_screen_never_stays_for_good() {
        let rules = Rules { client_first: false, client_after: CLIENT_AFTER };
        assert_eq!(step(&Seen { elapsed: S(90), ..Default::default() }, &rules, true), Step::Leave);
        assert_eq!(step(&Seen { elapsed: S(90), game_running: true, ..Default::default() }, &rules, true), Step::Wait);
        assert_eq!(step(&Seen { elapsed: S(180), game_running: true, ..Default::default() }, &rules, true), Step::Leave);
        assert_eq!(step(&Seen { elapsed: S(3), away: S(1), ..Default::default() }, &rules, false), Step::Leave);
    }
}
