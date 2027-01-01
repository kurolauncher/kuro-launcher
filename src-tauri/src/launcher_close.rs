//! "Close the launcher": only the stores Kuro itself caused to open, asked to
//! quit the way an installer asks (Restart Manager), never killed. A launcher
//! that says no stays open.
//!
//! Battle.net, HoYoPlay and the Xbox app close once the game runs: it doesn't
//! need them. The others wait for the end of the game and its cloud saves.

use std::collections::{BTreeSet, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::proc_scan::ProcLite;

struct Store {
    key: &'static str,
    label: &'static str,
    /// Process, and part of the folder it runs from.
    clients: &'static [(&'static str, &'static str)],
    /// The game runs without it.
    during_game: bool,
}

/// Closed in this order: a store opened by another one goes first.
/// Never an anti-cheat or a Windows service (vgtray, EABackgroundService…).
const STORES: &[Store] = &[
    Store { key: "battlenet", label: "Battle.net", clients: &[("battle.net.exe", r"\battle.net\")], during_game: true },
    Store { key: "hoyo", label: "HoYoPlay", clients: &[("hyp.exe", "hoyoplay"), ("hoyoplay.exe", "hoyoplay")], during_game: true },
    Store { key: "xbox", label: "Xbox", clients: &[("xboxpcapp.exe", r"\windowsapps\")], during_game: true },
    Store { key: "ubisoft", label: "Ubisoft Connect", clients: &[("upc.exe", "ubisoft"), ("ubisoftconnect.exe", "ubisoft")], during_game: false },
    Store { key: "ea", label: "EA App", clients: &[("eadesktop.exe", r"\ea desktop\")], during_game: false },
    Store { key: "rockstar", label: "Rockstar", clients: &[("launcher.exe", r"\rockstar games\launcher\")], during_game: false },
    Store { key: "gog", label: "GOG Galaxy", clients: &[("galaxyclient.exe", r"\gog galaxy\")], during_game: false },
    Store { key: "epic", label: "Epic Games", clients: &[("epicgameslauncher.exe", "epic games")], during_game: false },
    Store { key: "steam", label: "Steam", clients: &[("steam.exe", "steam")], during_game: false },
    Store { key: "riot", label: "Riot Client", clients: &[("riotclientservices.exe", r"\riot client\"), ("riot client.exe", r"\riot client\")], during_game: false },
];

/// The game settles in before its launcher goes.
const INTO_GAME: Duration = Duration::from_secs(45);
/// Cloud saves are sent once the game is closed.
const AFTER_GAME: Duration = Duration::from_secs(60);
/// A game not seen by then never started: the launcher is left alone.
const START_LIMIT: Duration = Duration::from_secs(15 * 60);
/// An endless download isn't waited for.
const END_LIMIT: Duration = Duration::from_secs(30 * 60);

struct Watch {
    /// Start of the first launch, in seconds since 1970 (as process times).
    since: u64,
    launched: Instant,
    game_seen: Option<Instant>,
    /// When no game was left.
    ended: Option<Instant>,
    /// Client processes that came with the game: (pid, start time).
    opened: HashSet<(u32, u64)>,
    closed_during: bool,
}

static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

fn store_of(p: &ProcLite) -> Option<&'static Store> {
    let path = p.exe.as_ref()?.to_string_lossy().to_ascii_lowercase();
    STORES.iter().find(|s| s.clients.iter().any(|(name, dir)| *name == p.name && path.contains(dir)))
}

pub fn store_key(p: &ProcLite) -> Option<&'static str> {
    store_of(p).map(|s| s.key)
}

pub fn store_label(source: &str) -> Option<&'static str> {
    STORES.iter().find(|s| s.key == source).map(|s| s.label)
}

/// Before PLAY: a launcher that appears from now on was opened by Kuro.
pub fn note_launch() {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut watch = WATCH.lock().unwrap_or_else(|e| e.into_inner());
    // Second game in a row: what the first one opened is still Kuro's.
    let opened = watch.take().map(|w| w.opened).unwrap_or_default();
    *watch = Some(Watch { since: now, launched: Instant::now(), game_seen: None, ended: None, opened, closed_during: false });
}

#[derive(Debug, PartialEq)]
enum Step {
    Wait,
    CloseDuring,
    CloseAfter,
    Forget,
}

impl Watch {
    fn step(&mut self, playing: bool, now: Instant) -> Step {
        if playing {
            self.ended = None;
            let seen = *self.game_seen.get_or_insert(now);
            if !self.closed_during && now.duration_since(seen) >= INTO_GAME {
                self.closed_during = true;
                return Step::CloseDuring;
            }
            return Step::Wait;
        }
        if self.game_seen.is_none() {
            return if now.duration_since(self.launched) >= START_LIMIT { Step::Forget } else { Step::Wait };
        }
        let since = now.duration_since(*self.ended.get_or_insert(now));
        if since >= END_LIMIT {
            Step::Forget
        } else if since >= AFTER_GAME {
            Step::CloseAfter
        } else {
            Step::Wait
        }
    }

    /// Launchers that start until the game has settled in came with it.
    fn collecting(&self) -> bool {
        !self.closed_during
    }
}

/// Every few seconds. `kept`: stores the player wants left open.
pub fn tick(enabled: bool, kept: &BTreeSet<String>, playing: bool) {
    let mut guard = WATCH.lock().unwrap_or_else(|e| e.into_inner());
    let Some(watch) = guard.as_mut() else { return };
    if !enabled {
        *guard = None;
        return;
    }
    if watch.collecting() {
        let found = crate::proc_scan::processes();
        watch.opened.extend(
            found.iter().filter(|p| p.start_time >= watch.since && store_of(p).is_some()).map(|p| (p.pid, p.start_time)),
        );
    }
    let step = watch.step(playing, Instant::now());
    let during = match step {
        Step::Wait => return,
        Step::Forget => {
            *guard = None;
            return;
        }
        Step::CloseDuring => true,
        Step::CloseAfter => false,
    };
    // An update in progress would be cut: looked at again next time.
    if !during && !watch.opened.is_empty() && busy() {
        return;
    }
    let opened = watch.opened.clone();
    if !during {
        *guard = None;
    }
    drop(guard);
    if !opened.is_empty() {
        let kept = kept.clone();
        // Restart Manager waits for each launcher to answer.
        std::thread::spawn(move || close(&opened, &kept, during));
    }
}

fn busy() -> bool {
    crate::downloads::list_downloads()
        .iter()
        .any(|d| matches!(d.state.as_str(), "downloading" | "installing" | "verifying"))
}

fn close(opened: &HashSet<(u32, u64)>, kept: &BTreeSet<String>, during: bool) {
    let found = crate::proc_scan::processes();
    let front = crate::focus_log::front_pid();
    for store in STORES.iter().filter(|s| (s.during_game || !during) && !kept.contains(s.key)) {
        let running: Vec<&ProcLite> = found.iter().filter(|p| store_of(p).is_some_and(|s| s.key == store.key)).collect();
        // All of it came with the game, and the player isn't using it now.
        if running.is_empty()
            || running.iter().any(|p| !opened.contains(&(p.pid, p.start_time)) || Some(p.pid) == front)
        {
            continue;
        }
        let steam = running.iter().find(|_| store.key == "steam").and_then(|p| p.exe.clone());
        let closed = match steam {
            // Steam's own way out: it finishes its cloud saves first.
            Some(exe) => std::process::Command::new(exe).arg("-shutdown").spawn().is_ok(),
            None => running.iter().filter(|p| ask_to_quit(p.pid, Duration::from_secs(30))).count() > 0,
        };
        let label = store.label;
        crate::capture::record_engine_event(if closed {
            crate::tr!("{label} fermé (ouvert par Kuro)", "{label} closed (opened by Kuro)")
        } else {
            crate::tr!("{label} n'a pas voulu se fermer : laissé ouvert", "{label} declined to close: left open")
        });
    }
}

/// Asks one program to quit, as an installer does (WM_QUERYENDSESSION, then
/// WM_ENDSESSION). Nothing is forced: false when it refuses, or is still there
/// after `limit` (30 s at most, Windows' own patience).
#[cfg(target_os = "windows")]
pub fn ask_to_quit(pid: u32, limit: Duration) -> bool {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, FILETIME};
    use windows::Win32::System::RestartManager::{
        RmCancelCurrentTask, RmEndSession, RmRegisterResources, RmShutdown, RmStartSession, CCH_RM_SESSION_KEY, RM_UNIQUE_PROCESS,
    };
    use windows::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    unsafe {
        // Refused for a launcher run as administrator: then it stays open.
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let mut created = FILETIME::default();
        let (mut a, mut b, mut c) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        let known = GetProcessTimes(process, &mut created, &mut a, &mut b, &mut c).is_ok();
        let _ = CloseHandle(process);
        if !known {
            return false;
        }
        let mut session = 0u32;
        let mut key = [0u16; CCH_RM_SESSION_KEY as usize + 1];
        if RmStartSession(&mut session, 0, PWSTR(key.as_mut_ptr())) != ERROR_SUCCESS {
            return false;
        }
        let target = [RM_UNIQUE_PROCESS { dwProcessId: pid, ProcessStartTime: created }];
        let done = (std::sync::Mutex::new(false), std::sync::Condvar::new());
        let closed = std::thread::scope(|s| {
            s.spawn(|| {
                let waiting = done.0.lock().unwrap_or_else(|e| e.into_inner());
                let (over, _) = done.1.wait_timeout_while(waiting, limit, |over| !*over).unwrap_or_else(|e| e.into_inner());
                if !*over {
                    let _ = RmCancelCurrentTask(session);
                }
            });
            let closed = RmRegisterResources(session, None, Some(&target), None) == ERROR_SUCCESS
                && RmShutdown(session, 0, None) == ERROR_SUCCESS;
            *done.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
            done.1.notify_all();
            closed
        });
        let _ = RmEndSession(session);
        closed
    }
}

#[cfg(not(target_os = "windows"))]
fn ask_to_quit(_pid: u32, _limit: Duration) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn watch(now: Instant) -> Watch {
        Watch { since: 0, launched: now, game_seen: None, ended: None, opened: HashSet::new(), closed_during: false }
    }

    #[test]
    fn closes_once_in_the_game_then_once_after_it() {
        let t = Instant::now();
        let at = |s| t + Duration::from_secs(s);
        let mut w = watch(t);
        assert_eq!(w.step(false, at(30)), Step::Wait);
        assert_eq!(w.step(true, at(40)), Step::Wait);
        assert_eq!(w.step(true, at(85)), Step::CloseDuring);
        assert_eq!(w.step(true, at(90)), Step::Wait);
        assert_eq!(w.step(false, at(600)), Step::Wait);
        // The game came back (restart, launcher then game): the wait starts over.
        assert_eq!(w.step(true, at(630)), Step::Wait);
        assert_eq!(w.step(false, at(640)), Step::Wait);
        assert_eq!(w.step(false, at(690)), Step::Wait);
        assert_eq!(w.step(false, at(700)), Step::CloseAfter);
        assert_eq!(w.step(false, at(640 + 1800)), Step::Forget);
    }

    #[test]
    fn a_game_that_never_starts_is_forgotten() {
        let t = Instant::now();
        assert_eq!(watch(t).step(false, t + START_LIMIT), Step::Forget);
    }

    #[test]
    fn only_the_real_launchers_are_recognised() {
        let p = |name: &str, exe: &str| ProcLite { pid: 1, name: name.into(), exe: Some(exe.into()), start_time: 0 };
        let key = |name: &str, exe: &str| store_of(&p(name, exe)).map(|s| s.key);
        assert_eq!(key("launcher.exe", r"C:\Program Files\Rockstar Games\Launcher\Launcher.exe"), Some("rockstar"));
        assert_eq!(key("launcher.exe", r"D:\Games\Other\Launcher.exe"), None);
        assert_eq!(key("epicgameslauncher.exe", r"C:\Program Files (x86)\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe"), Some("epic"));
        for name in ["vgtray.exe", "vgc.exe", "eabackgroundservice.exe", "easyanticheat_eos.exe", "gamingservices.exe"] {
            assert!(STORES.iter().all(|s| s.clients.iter().all(|(n, _)| *n != name)));
        }
    }
}
