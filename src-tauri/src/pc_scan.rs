//! "PC scan": the apps open now and those that start with Windows, and which
//! ones a player can do without. Nothing is closed or turned off unless the
//! player picked it: Kuro asks the app to quit as an installer does (it may
//! refuse), and startup entries are switched off as in the Task Manager,
//! never deleted.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::AppHandle;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowLongW, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible, GWL_EXSTYLE,
    WS_EX_TOOLWINDOW,
};
use winreg::enums::{RegType, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
use winreg::{RegKey, RegValue};

use crate::known_apps::{by_entry, by_path, Advice, Kind, Known};
use crate::windows_native::{file_texts, shell_run, shell_run_as, split_command};

#[derive(Serialize, Debug, Clone)]
pub struct RunningApp {
    /// Names it in `close_apps`.
    key: String,
    label: String,
    kind: Kind,
    advice: Advice,
    company: String,
    ram_mb: u64,
    /// Share of the whole processor, in %.
    cpu: f32,
    /// A window of it is on screen or in the taskbar.
    window: bool,
}

#[derive(Serialize, Debug, Clone)]
pub struct StartupApp {
    id: String,
    label: String,
    kind: Kind,
    advice: Advice,
    company: String,
    enabled: bool,
    /// Set for the whole PC: only Windows' own page can change it.
    locked: bool,
    /// Its program is gone.
    missing: bool,
    /// Memory it uses right now.
    ram_mb: Option<u64>,
}

#[derive(Serialize, Debug)]
pub struct AppScan {
    apps: Vec<RunningApp>,
    startup: Vec<StartupApp>,
    /// Programs left out of the list: Windows, drivers, sound, anti-cheat.
    spared: usize,
    /// Closed before each game.
    before_game: BTreeSet<String>,
    /// Closed by Kuro and not reopened yet.
    closed: Vec<String>,
}

/* Open apps */

struct Proc {
    pid: u32,
    parent: Option<u32>,
    name: String,
    exe: PathBuf,
    /// Lowercase, with backslashes.
    path: String,
    cmd: Vec<String>,
    start: u64,
    ram: u64,
    cpu: f32,
}

/// Every program of this Windows session. With `measure`, takes a second to
/// see how busy each one is.
fn snapshot(measure: bool) -> Vec<Proc> {
    let mut sys = System::new();
    let mut kind = ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet).with_cmd(UpdateKind::OnlyIfNotSet).with_memory();
    if measure {
        kind = kind.with_cpu();
    }
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
    if measure {
        std::thread::sleep(Duration::from_millis(1000));
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
    }
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()) as f32;
    let here = sysinfo::get_current_pid().ok().and_then(|pid| sys.process(pid)).and_then(|p| p.session_id());
    sys.processes()
        .iter()
        .filter(|(_, p)| !crate::proc_scan::is_over(p) && p.session_id() == here)
        .filter_map(|(pid, p)| {
            let exe = p.exe()?.to_path_buf();
            Some(Proc {
                pid: pid.as_u32(),
                parent: p.parent().map(|p| p.as_u32()),
                name: p.name().to_string_lossy().to_lowercase(),
                path: exe.to_string_lossy().replace('/', "\\").to_lowercase(),
                exe,
                cmd: p.cmd().iter().map(|a| a.to_string_lossy().into_owned()).collect(),
                start: p.start_time(),
                // Shared pages are in the working set of each process: the smaller is closer to the truth.
                ram: p.memory().min(p.virtual_memory()),
                cpu: p.cpu_usage() / threads,
            })
        })
        .collect()
}

/// The folder that is the whole app: `C:\Program Files\Foo`, `...\Local\Programs\Foo`.
fn app_folder(path: &str) -> &str {
    const BASES: &[(&str, usize)] = &[
        (r"\appdata\local\programs\", 1),
        (r"\appdata\local\", 1),
        (r"\appdata\roaming\", 1),
        (r"\program files\windowsapps\", 1),
        (r"\program files\", 1),
        (r"\program files (x86)\", 1),
        (r"\programdata\", 1),
    ];
    for (base, depth) in BASES {
        let Some(start) = path.find(base).map(|i| i + base.len()) else { continue };
        if let Some((end, _)) = path[start..].match_indices('\\').nth(depth - 1) {
            return &path[..start + end];
        }
    }
    path.rsplit_once('\\').map_or(path, |(dir, _)| dir)
}

/// Makers of drivers and of Windows itself: their programs are left alone.
fn is_system_maker(company: &str) -> bool {
    let company = company.to_lowercase();
    ["microsoft", "nvidia", "advanced micro devices", "intel", "realtek", "asustek", "lenovo", "dell inc", "hp inc", "hewlett", "acer inc", "micro-star", "synaptics", "elan micro", "dolby"]
        .iter()
        .any(|m| company.contains(m))
}

struct Group {
    key: String,
    known: Option<&'static Known>,
    /// Indexes in the snapshot.
    procs: Vec<usize>,
}

/// What is never offered: (Kuro and the programs it belongs to or started,
/// the folders of the games).
struct Spared {
    pids: HashSet<u32>,
    folders: Vec<String>,
}

/// Where the stores put their games, for those Kuro hasn't listed.
const GAME_FOLDERS: &[&str] = &[
    r"\steamapps\common\",
    r"\epic games\",
    r"\riot games\",
    r"\gog games\",
    r"\gog galaxy\games\",
    r"\ea games\",
    r"\ubisoft game launcher\games\",
    r"\rockstar games\",
    r"\xboxgames\",
];

/// Somebody's work in a terminal, not an app.
const TERMINALS: &[&str] = &["bash.exe", "sh.exe", "mintty.exe", "git.exe", "node.exe", "python.exe", "pwsh.exe", "ssh.exe", "cargo.exe", "wsl.exe"];

impl Spared {
    fn new(app: Option<&AppHandle>, procs: &[Proc]) -> Self {
        let by_pid: HashMap<u32, &Proc> = procs.iter().map(|p| (p.pid, p)).collect();
        let me = std::process::id();
        let mut pids = HashSet::from([me]);
        let mut up = by_pid.get(&me).copied();
        while let Some(parent) = up.and_then(|p| parent_of(p, &by_pid)) {
            if !pids.insert(parent.pid) {
                break;
            }
            up = Some(parent);
        }
        for p in procs {
            let mut up = Some(p);
            for _ in 0..16 {
                let Some(now) = up else { break };
                if now.pid == me {
                    pids.insert(p.pid);
                    break;
                }
                up = parent_of(now, &by_pid);
            }
        }
        pids.extend(crate::focus_log::game_pids());
        let folders = app
            .map(crate::commands::get_games_cached)
            .unwrap_or_default()
            .iter()
            .filter_map(|g| g.install_dir.as_deref())
            .map(|d| d.replace('/', "\\").trim_end_matches('\\').to_lowercase())
            // A game listed at the root of a drive says nothing.
            .filter(|d| d.len() > 3)
            .map(|d| d + "\\")
            .collect();
        Self { pids, folders }
    }

    fn has(&self, p: &Proc) -> bool {
        // Steam also installs apps, Wallpaper Engine for one: those are known.
        self.pids.contains(&p.pid)
            || (by_path(&p.path).is_none()
                && (self.folders.iter().any(|f| p.path.starts_with(f.as_str())) || GAME_FOLDERS.iter().any(|f| p.path.contains(f))))
    }
}

/// A process number can be reused: a parent is older than its child.
fn parent_of<'a>(p: &Proc, by_pid: &HashMap<u32, &'a Proc>) -> Option<&'a Proc> {
    by_pid.get(&p.parent?).copied().filter(|parent| parent.start <= p.start && parent.pid != p.pid)
}

fn windows_dir() -> String {
    std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase() + "\\"
}

/// Puts the processes of one app together. What isn't the player's to close is left out.
fn group(procs: &[Proc], spared: &Spared) -> Vec<Group> {
    let by_pid: HashMap<u32, &Proc> = procs.iter().map(|p| (p.pid, p)).collect();
    let windows = windows_dir();
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    for (i, p) in procs.iter().enumerate() {
        if spared.has(p) {
            continue;
        }
        // Edge's web view belongs to the app that shows it.
        let mut owner = Some(p);
        for _ in 0..8 {
            match owner {
                Some(o) if o.name == "msedgewebview2.exe" => owner = parent_of(o, &by_pid),
                _ => break,
            }
        }
        let Some(o) = owner.filter(|o| o.name != "msedgewebview2.exe" && !spared.has(o)) else { continue };
        let known = by_path(&o.path);
        if known.is_none() && (o.path.starts_with(&windows) || TERMINALS.contains(&o.name.as_str()) || o.path.contains(r"\git\usr\bin\") || crate::optimizer::is_sensitive_process(&o.name)) {
            continue;
        }
        if known.is_some_and(|k| k.close == Advice::Keep) {
            continue;
        }
        let key = known.map_or_else(|| app_folder(&o.path).to_string(), |k| k.label.to_string());
        groups.entry(key.clone()).or_insert_with(|| Group { key, known, procs: Vec::new() }).procs.push(i);
    }
    groups.into_values().collect()
}

/// Processes with a window the player can see (taskbar included).
fn pids_with_window() -> HashSet<u32> {
    unsafe extern "system" fn visit(hwnd: HWND, out: LPARAM) -> BOOL {
        unsafe {
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
            let tool = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
            if IsWindowVisible(hwnd).as_bool() && cloaked == 0 && !tool && GetWindowTextLengthW(hwnd) > 0 {
                let mut pid = 0;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                (*(out.0 as *mut HashSet<u32>)).insert(pid);
            }
        }
        true.into()
    }
    let mut pids = HashSet::new();
    let _ = unsafe { EnumWindows(Some(visit), LPARAM(&raw mut pids as isize)) };
    pids
}

/// Small unknown programs would only make the list longer.
const WORTH_SHOWING: u64 = 40 * 1024 * 1024;

fn running_apps(procs: &[Proc], groups: &[Group], clips_on: bool, playing: bool) -> Vec<RunningApp> {
    let windows = pids_with_window();
    let mut out: Vec<RunningApp> = groups
        .iter()
        .filter_map(|g| {
            let members = || g.procs.iter().map(|i| &procs[*i]);
            let ram: u64 = members().map(|p| p.ram).sum();
            let cpu: f32 = members().map(|p| p.cpu).sum();
            let (label, company, kind, advice) = match g.known {
                Some(k) => (k.label.to_string(), String::new(), k.kind, k.close),
                None => {
                    if ram < WORTH_SHOWING && cpu < 1.0 {
                        return None;
                    }
                    let main = members().max_by_key(|p| p.ram)?;
                    let (name, company) = file_texts(&main.exe).unwrap_or_default();
                    if is_system_maker(if company.is_empty() { &name } else { &company }) {
                        return None;
                    }
                    let name = if name.is_empty() { main.exe.file_stem()?.to_string_lossy().into_owned() } else { name };
                    (name, company, Kind::Unknown, Advice::Choice)
                }
            };
            let advice = match kind {
                // Without Kuro's clips, it isn't a duplicate.
                Kind::Recorder if !clips_on => Advice::Choice,
                // The game may need its launcher.
                Kind::Launcher if playing => Advice::Choice,
                _ => advice,
            };
            Some(RunningApp {
                key: g.key.clone(),
                label,
                kind,
                advice,
                company,
                ram_mb: ram / (1024 * 1024),
                cpu: (cpu * 10.0).round() / 10.0,
                window: members().any(|p| windows.contains(&p.pid)),
            })
        })
        .collect();
    out.sort_by_key(|a| (a.advice != Advice::Off, a.kind == Kind::Unknown, std::cmp::Reverse(a.ram_mb)));
    out
}

/* Closing */

/// What it takes to open an app again.
#[derive(Clone)]
struct Reopen {
    label: String,
    exe: PathBuf,
    args: String,
    /// Store apps can't be started from their file.
    store_id: Option<String>,
    /// Without one when it was closed: it comes back the same way.
    window: bool,
}

fn store_id(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut id = [0u16; 256];
        let mut len = id.len() as u32;
        let found = GetApplicationUserModelId(process, &mut len, PWSTR(id.as_mut_ptr())).is_ok();
        let _ = CloseHandle(process);
        found.then(|| String::from_utf16_lossy(&id[..(len as usize).saturating_sub(1)]))
    }
}

/// One command line from its arguments (the program itself left out).
fn join_args(args: &[String]) -> String {
    args.iter()
        .map(|a| if a.is_empty() || a.contains([' ', '\t', '"']) { format!("\"{}\"", a.replace('"', "\\\"")) } else { a.clone() })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Reopen {
    fn new(p: &Proc, label: &str, kind: Option<Kind>, window: bool) -> Self {
        let mut args = p.cmd.get(1..).unwrap_or_default().to_vec();
        if kind == Some(Kind::Browser) {
            // Same profile, and for those made from Chromium the same tabs.
            args.retain(|a| a.starts_with("--user-data-dir") || a.starts_with("--profile-directory"));
            if p.name != "firefox.exe" {
                args.push(if window { "--restore-last-session" } else { "--no-startup-window" }.into());
            }
        }
        // They were in the notification area.
        if !window && matches!(p.name.as_str(), "steam.exe" | "epicgameslauncher.exe") && !args.iter().any(|a| a == "-silent") {
            args.push("-silent".into());
        }
        Self { label: label.into(), exe: p.exe.clone(), args: join_args(&args), store_id: store_id(p.pid), window }
    }

    fn open(&self) -> bool {
        match &self.store_id {
            Some(id) => shell_run("explorer.exe", &format!(r"shell:AppsFolder\{id}"), None, false),
            None => shell_run_as(&self.exe.to_string_lossy(), &self.args, self.exe.parent(), false, !self.window),
        }
        .is_ok()
    }
}

#[derive(Serialize, Debug, Clone)]
pub struct CloseResult {
    key: String,
    label: String,
    closed: bool,
}

/// How long an app may take to save its things and go.
const QUIT_LIMIT: Duration = Duration::from_secs(8);

struct Target {
    key: String,
    label: String,
    /// (pid, start time) of the processes that started the others.
    roots: Vec<(u32, u64)>,
    /// Those and the ones they started.
    all: Vec<(u32, u64)>,
    kind: Option<Kind>,
    window: bool,
    reopen: Vec<Reopen>,
    /// Steam has its own way out.
    steam: Option<PathBuf>,
}

fn targets(procs: &[Proc], groups: Vec<Group>, keys: &BTreeSet<String>, windows: &HashSet<u32>) -> Vec<Target> {
    groups
        .into_iter()
        .filter(|g| keys.contains(&g.key))
        .map(|g| {
            let members: Vec<&Proc> = g.procs.iter().map(|i| &procs[*i]).collect();
            let inside: HashMap<u32, &Proc> = members.iter().map(|p| (p.pid, *p)).collect();
            let roots: Vec<&&Proc> = members.iter().filter(|p| parent_of(p, &inside).is_none()).collect();
            let label = match g.known {
                Some(k) => k.label.to_string(),
                None => members
                    .iter()
                    .max_by_key(|p| p.ram)
                    .and_then(|p| file_texts(&p.exe).map(|t| t.0).filter(|n| !n.is_empty()))
                    .unwrap_or_else(|| g.key.rsplit('\\').next().unwrap_or(&g.key).to_string()),
            };
            // The first one started is the app; the rest are its helpers.
            let main = roots.iter().min_by_key(|p| p.start);
            let window = members.iter().any(|p| windows.contains(&p.pid));
            let kind = g.known.map(|k| k.kind);
            let steam = (label == "Steam").then(|| members.iter().find(|p| p.name == "steam.exe").map(|p| p.exe.clone())).flatten();
            Target {
                // Windows starts Phone Link again by itself.
                reopen: main
                    .filter(|_| window || kind != Some(Kind::Phone))
                    .map(|p| Reopen::new(p, &label, kind, window))
                    .into_iter()
                    .collect(),
                roots: roots.iter().map(|p| (p.pid, p.start)).collect(),
                all: members.iter().map(|p| (p.pid, p.start)).collect(),
                kind,
                window,
                key: g.key,
                label,
                steam,
            }
        })
        .collect()
}

fn alive(ids: &[(u32, u64)]) -> Vec<(u32, u64)> {
    let running = crate::proc_scan::processes();
    ids.iter().filter(|id| running.iter().any(|p| (p.pid, p.start_time) == **id)).copied().collect()
}

/// Ends it on the spot, as "End task" does.
fn end(ids: &[(u32, u64)]) {
    for (pid, _) in alive(ids) {
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_TERMINATE, false, pid) {
                let _ = TerminateProcess(process, 0);
                let _ = CloseHandle(process);
            }
        }
    }
}

/// True once it is gone. `force`: the player asked for it after it refused.
fn close(t: &Target, force: bool) -> bool {
    // A browser left in the background has no window to ask, so no tab to lose.
    if force || (t.kind == Some(Kind::Browser) && !t.window) {
        end(&t.roots);
        end(&t.all);
    } else if let Some(exe) = &t.steam {
        let _ = std::process::Command::new(exe).arg("-shutdown").spawn();
    } else {
        std::thread::scope(|s| {
            for (pid, _) in alive(&t.roots) {
                s.spawn(move || crate::launcher_close::ask_to_quit(pid, QUIT_LIMIT));
            }
        });
    }
    // Steam says goodbye to its servers first. For the others, the list of
    // processes can be 1.5 s old.
    let limit = Instant::now() + if t.steam.is_some() { QUIT_LIMIT * 2 } else { Duration::from_secs(3) };
    loop {
        if alive(&t.roots).is_empty() {
            return true;
        }
        if Instant::now() >= limit {
            return false;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

fn close_all(targets: Vec<Target>, force: bool) -> (Vec<CloseResult>, Vec<Reopen>) {
    let done: Vec<(Target, bool)> = std::thread::scope(|s| {
        let running: Vec<_> = targets.into_iter().map(|t| s.spawn(move || { let ok = close(&t, force); (t, ok) })).collect();
        running.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    let mut reopen = Vec::new();
    let results = done
        .into_iter()
        .map(|(t, closed)| {
            if closed {
                reopen.extend(t.reopen);
            }
            CloseResult { key: t.key, label: t.label, closed }
        })
        .collect();
    (results, reopen)
}

/// Closed from the scan, for "Reopen".
static CLOSED: Mutex<Vec<Reopen>> = Mutex::new(Vec::new());

/// Asks the apps the player picked to quit. `force`: ends those that refused,
/// once the player agreed to that too.
#[tauri::command(async)]
pub fn close_apps(app: AppHandle, keys: Vec<String>, force: bool) -> Vec<CloseResult> {
    let procs = snapshot(false);
    let groups = group(&procs, &Spared::new(Some(&app), &procs));
    let mut targets = targets(&procs, groups, &keys.into_iter().collect(), &pids_with_window());
    if force && PLAYING.load(Ordering::Relaxed) {
        // The game running may belong to it.
        targets.retain(|t| t.kind != Some(Kind::Launcher));
    }
    let (results, reopen) = close_all(targets, force);
    CLOSED.lock().unwrap_or_else(|e| e.into_inner()).extend(reopen);
    results
}

/// Opens again what `close_apps` closed. Gives back the names of those that started.
#[tauri::command(async)]
pub fn reopen_apps() -> Vec<String> {
    let closed = std::mem::take(&mut *CLOSED.lock().unwrap_or_else(|e| e.into_inner()));
    closed.into_iter().filter(Reopen::open).map(|r| r.label).collect()
}

/* Before each game */

struct Session {
    launched: Instant,
    seen: bool,
    ended: Option<Instant>,
    closed: Vec<Reopen>,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);
/// A game is running, as the watcher last saw.
static PLAYING: AtomicBool = AtomicBool::new(false);
/// The game may come back (restart, launcher then game).
const AFTER_GAME: Duration = Duration::from_secs(20);
/// A game not seen by then never started.
const START_LIMIT: Duration = Duration::from_secs(10 * 60);

impl Session {
    /// True when it is time to open everything again.
    fn over(&mut self, playing: bool, now: Instant) -> bool {
        if playing {
            self.seen = true;
            self.ended = None;
            return false;
        }
        if !self.seen {
            return now.duration_since(self.launched) >= START_LIMIT;
        }
        now.duration_since(*self.ended.get_or_insert(now)) >= AFTER_GAME
    }
}

/// On PLAY: closes the apps the player chose to always close. `source`: the
/// game's store, whose launcher stays.
pub fn before_game(app: &AppHandle, chosen: &BTreeSet<String>, source: &str) {
    if chosen.is_empty() {
        return;
    }
    let store = crate::launcher_close::store_label(source);
    let keys: BTreeSet<String> = chosen.iter().filter(|k| Some(k.as_str()) != store).cloned().collect();
    let app = app.clone();
    std::thread::spawn(move || {
        let procs = snapshot(false);
        let groups = group(&procs, &Spared::new(Some(&app), &procs));
        let (results, reopen) = close_all(targets(&procs, groups, &keys, &pids_with_window()), false);
        let names = |closed: bool| results.iter().filter(|r| r.closed == closed).map(|r| r.label.as_str()).collect::<Vec<_>>().join(", ");
        let (gone, refused) = (names(true), names(false));
        if !gone.is_empty() {
            crate::capture::record_engine_event(crate::tr!("Fermé avant la partie : {gone}", "Closed before the game: {gone}"));
        }
        if !refused.is_empty() {
            crate::capture::record_engine_event(crate::tr!("N'a pas voulu se fermer : {refused}", "Declined to close: {refused}"));
        }
        let mut session = SESSION.lock().unwrap_or_else(|e| e.into_inner());
        // Second game in a row: what the first one closed is still to be reopened.
        let mut closed = session.take().map(|s| s.closed).unwrap_or_default();
        closed.extend(reopen);
        if !closed.is_empty() {
            *session = Some(Session { launched: Instant::now(), seen: false, ended: None, closed });
        }
    });
}

/// The apps to close before each game: an empty list turns it off.
#[tauri::command(async)]
pub fn set_close_before_game(app: AppHandle, keys: BTreeSet<String>) -> Result<(), String> {
    let _edit = crate::storage::lock_settings();
    let mut settings = crate::storage::load_settings(&app);
    settings.close_before_game = keys;
    crate::storage::save_settings_to_disk(&app, &settings)
}

/// Every few seconds.
pub fn tick(playing: bool) {
    PLAYING.store(playing, Ordering::Relaxed);
    let mut guard = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    if !guard.as_mut().is_some_and(|s| s.over(playing, Instant::now())) {
        return;
    }
    let closed = guard.take().map(|s| s.closed).unwrap_or_default();
    drop(guard);
    let back: Vec<String> = closed.iter().filter(|r| r.open()).map(|r| r.label.clone()).collect();
    if !back.is_empty() {
        let names = back.join(", ");
        crate::capture::record_engine_event(crate::tr!("Rouvert après la partie : {names}", "Reopened after the game: {names}"));
    }
}

/* Startup */

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
const TASKS: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";
const PACKAGES: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

/// Windows' mark for an entry: an even first byte means on, no mark too.
fn approved(mark: Option<&[u8]>) -> bool {
    mark.and_then(|b| b.first()).is_none_or(|b| b & 1 == 0)
}

/// The same mark as the Task Manager: 3 and the date when off.
fn mark(on: bool, now: SystemTime) -> Vec<u8> {
    let mut bytes = vec![0u8; 12];
    bytes[0] = if on { 2 } else { 3 };
    if !on {
        // Windows counts in tenths of a microsecond since 1601.
        let ticks = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64 / 100 + 116_444_736_000_000_000;
        bytes[4..].copy_from_slice(&ticks.to_le_bytes());
    }
    bytes
}

/// `%ProgramFiles%\Foo` with the real folder.
fn expand(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('%') {
        out.push_str(before);
        match after.split_once('%').and_then(|(name, tail)| Some((std::env::var(name).ok()?, tail))) {
            Some((value, tail)) => {
                out.push_str(&value);
                rest = tail;
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out + rest
}

/// The program a startup command really starts. Discord and others go through
/// `Update.exe --processStart Discord.exe`.
fn program_of(command: &str) -> PathBuf {
    let (program, args) = split_command(&expand(command));
    let program = PathBuf::from(program);
    let started = args.split_once("--processStart").map(|(_, rest)| rest.trim_start_matches([' ', '=']).trim_start());
    let name = started.map(|s| match s.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next().unwrap_or(quoted),
        None => s.split_whitespace().next().unwrap_or(s),
    });
    match (name, program.parent()) {
        (Some(name), Some(dir)) if !name.is_empty() => dir.join(name),
        _ => program,
    }
}

/// Gone for sure: a full path on a drive that is there.
fn is_missing(program: &Path) -> bool {
    program.is_absolute()
        && program.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))
        && program.ancestors().last().is_some_and(Path::exists)
        && matches!(program.try_exists(), Ok(false))
}

/// Where a shortcut leads.
fn shortcut_target(link: &Path) -> Option<PathBuf> {
    use windows::core::{Interface, HSTRING};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READ,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    unsafe {
        // Refused when the thread is already set up another way: works all the same.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        shell.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(link), STGM_READ).ok()?;
        let mut path = [0u16; 1024];
        shell.GetPath(&mut path, std::ptr::null_mut(), 0).ok()?;
        let len = path.iter().position(|c| *c == 0).unwrap_or(0);
        (len > 0).then(|| PathBuf::from(String::from_utf16_lossy(&path[..len])))
    }
}

/// Memory of an open app, by the key of its group.
type Open = HashMap<String, u64>;

/// The words and the advice for one entry. `program`: what it starts, when known.
fn describe(id: String, entry: &str, program: Option<&Path>, enabled: bool, locked: bool, open: &Open) -> StartupApp {
    let path = program.map(|p| p.to_string_lossy().to_lowercase()).unwrap_or_default();
    let known = by_path(&path).or_else(|| by_entry(entry));
    // `Update.exe --processStart` names a program in a versioned folder: its updater is what must exist.
    let missing = program.is_some_and(is_missing) && program.and_then(Path::parent).is_none_or(|d| !d.join("Update.exe").exists());
    let (name, company) = program.filter(|_| known.is_none()).and_then(file_texts).unwrap_or_default();
    let key = known.map_or_else(|| app_folder(&path).to_string(), |k| k.label.to_string());
    let (label, kind, advice) = match known {
        Some(k) => (k.label.to_string(), k.kind, k.startup),
        None if is_system_maker(&company) || path.starts_with(&windows_dir()) => {
            (if name.is_empty() { entry.to_string() } else { name }, Kind::Essential, Advice::Keep)
        }
        None => (if name.is_empty() { entry.to_string() } else { name }, Kind::Unknown, Advice::Choice),
    };
    StartupApp {
        id,
        label,
        kind,
        advice: if missing { Advice::Off } else { advice },
        company,
        enabled,
        locked,
        missing,
        ram_mb: open.get(&key).map(|b| b / (1024 * 1024)).filter(|mb| *mb > 0),
    }
}

/// An entry of a Run key: its value as text.
fn run_entries(root: &RegKey, path: &str) -> Vec<(String, String)> {
    let Ok(key) = root.open_subkey_with_flags(path, KEY_READ) else { return Vec::new() };
    key.enum_values()
        .flatten()
        .map(|(name, _)| name)
        .filter(|n| !n.is_empty())
        .filter_map(|n| key.get_value::<String, _>(&n).ok().map(|command| (n, command)))
        .collect()
}

fn mark_of(root: &RegKey, list: &str, name: &str) -> Option<Vec<u8>> {
    root.open_subkey_with_flags(format!(r"{APPROVED}\{list}"), KEY_READ).ok()?.get_raw_value(name).ok().map(|v| v.bytes)
}

/// (id prefix, whole PC, key, its list of marks)
const RUN_KEYS: &[(&str, bool, &str, &str)] =
    &[("user", false, RUN, "Run"), ("pc", true, RUN, "Run"), ("pc32", true, RUN32, "Run32")];

fn startup_folder(whole_pc: bool) -> Option<PathBuf> {
    let base = std::env::var_os(if whole_pc { "ProgramData" } else { "APPDATA" })?;
    Some(PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs\Startup"))
}

fn is_kuro(program: &Path) -> bool {
    let own = std::env::current_exe().unwrap_or_default();
    program.to_string_lossy().eq_ignore_ascii_case(&own.to_string_lossy())
}

/// The name of a Store app: its own, or the end of its package name.
fn package_label(package: &str, shown: &[(String, String)]) -> String {
    let (name, publisher) = package.rsplit_once('_').unwrap_or((package, ""));
    let own = shown
        .iter()
        .find(|(full, label)| full.starts_with(&format!("{name}_")) && full.ends_with(publisher) && !label.starts_with("ms-resource"))
        .map(|(_, label)| label.clone());
    own.unwrap_or_else(|| name.rsplit('.').next().unwrap_or(name).to_string())
}

fn store_tasks(hkcu: &RegKey, open: &Open) -> Vec<StartupApp> {
    let Ok(root) = hkcu.open_subkey_with_flags(TASKS, KEY_READ) else { return Vec::new() };
    // Entries stay behind when an app is removed: only installed ones count.
    let installed: Vec<(String, String)> = hkcu
        .open_subkey_with_flags(PACKAGES, KEY_READ)
        .map(|k| {
            k.enum_keys()
                .flatten()
                .map(|full| {
                    let label = k.open_subkey_with_flags(&full, KEY_READ).and_then(|p| p.get_value::<String, _>("DisplayName")).unwrap_or_default();
                    (full, label)
                })
                .collect()
        })
        .unwrap_or_default();
    let mut out = Vec::new();
    for package in root.enum_keys().flatten() {
        let Some((name, publisher)) = package.rsplit_once('_') else { continue };
        if !installed.iter().any(|(full, _)| full.starts_with(&format!("{name}_")) && full.ends_with(publisher)) {
            continue;
        }
        let Ok(key) = root.open_subkey_with_flags(&package, KEY_READ) else { continue };
        for task in key.enum_keys().flatten() {
            let Ok(state) = key.open_subkey_with_flags(&task, KEY_READ).and_then(|t| t.get_value::<u32, _>("State")) else { continue };
            // 2 and 4: on. 3 and 4: decided by the administrator.
            let mut entry = describe(format!("task:{package}|{task}"), &package, None, matches!(state, 2 | 4), state > 2, open);
            if entry.kind == Kind::Unknown {
                entry.label = package_label(&package, &installed);
                if package.starts_with("Microsoft") {
                    (entry.kind, entry.advice) = (Kind::Essential, Advice::Keep);
                }
            }
            out.push(entry);
        }
    }
    out
}

fn startup_apps(open: &Open) -> Vec<StartupApp> {
    let (hkcu, hklm) = (RegKey::predef(HKEY_CURRENT_USER), RegKey::predef(HKEY_LOCAL_MACHINE));
    let mut out = Vec::new();
    for (prefix, whole_pc, path, list) in RUN_KEYS {
        let root = if *whole_pc { &hklm } else { &hkcu };
        for (name, command) in run_entries(root, path) {
            let program = program_of(&command);
            if is_kuro(&program) {
                continue;
            }
            let on = approved(mark_of(root, list, &name).as_deref());
            out.push(describe(format!("{prefix}:{name}"), &name, Some(&program), on, *whole_pc, open));
        }
    }
    for whole_pc in [false, true] {
        let root = if whole_pc { &hklm } else { &hkcu };
        let files = startup_folder(whole_pc).and_then(|d| std::fs::read_dir(d).ok());
        for file in files.into_iter().flatten().flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            if name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let link = name.to_lowercase().ends_with(".lnk");
            let program = if link { shortcut_target(&file.path()) } else { Some(file.path()) };
            if program.as_deref().is_some_and(is_kuro) {
                continue;
            }
            let on = approved(mark_of(root, "StartupFolder", &name).as_deref());
            let shown = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem);
            let prefix = if whole_pc { "pcfile" } else { "file" };
            out.push(describe(format!("{prefix}:{name}"), shown, program.as_deref(), on, whole_pc, open));
        }
    }
    out.extend(store_tasks(&hkcu, open));
    out.sort_by_key(|s| (!s.enabled, s.advice != Advice::Off, s.advice == Advice::Keep, std::cmp::Reverse(s.ram_mb), s.label.to_lowercase()));
    out
}

/// Turns a startup entry on or off, as the Task Manager does. Nothing is deleted.
#[tauri::command(async)]
pub fn set_startup_app(id: String, on: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let unknown = || crate::tr!("Cette appli n'est plus dans la liste de Windows.", "This app is no longer in Windows' list.");
    let (place, name) = id.split_once(':').ok_or_else(unknown)?;
    let refused = |e: std::io::Error| e.to_string();
    let list = match place {
        "user" if hkcu.open_subkey(RUN).is_ok_and(|k| k.get_raw_value(name).is_ok()) => "Run",
        "file" if !name.contains(['\\', '/']) && startup_folder(false).is_some_and(|d| d.join(name).exists()) => "StartupFolder",
        "task" => {
            let (package, task) = name.split_once('|').ok_or_else(unknown)?;
            let key = hkcu
                .open_subkey_with_flags(format!(r"{TASKS}\{package}\{task}"), KEY_READ | KEY_WRITE)
                .map_err(|_| unknown())?;
            return match key.get_value::<u32, _>("State") {
                Ok(0..=2) => key.set_value("State", &if on { 2u32 } else { 1 }).map_err(refused),
                _ => Err(unknown()),
            };
        }
        "pc" | "pc32" | "pcfile" => {
            return Err(crate::tr!(
                "Cette appli démarre pour tout le PC : à changer dans les Paramètres de Windows.",
                "This app starts for the whole PC: change it in Windows Settings."
            ))
        }
        _ => return Err(unknown()),
    };
    let (key, _) = hkcu.create_subkey(format!(r"{APPROVED}\{list}")).map_err(refused)?;
    key.set_raw_value(name, &RegValue { bytes: mark(on, SystemTime::now()), vtype: RegType::REG_BINARY }).map_err(refused)
}

#[tauri::command]
pub fn open_startup_page() -> Result<(), String> {
    crate::platform::open_uri("ms-settings:startupapps")
}

#[tauri::command(async)]
pub fn scan_apps(app: AppHandle) -> AppScan {
    let settings = crate::storage::load_settings(&app);
    let procs = snapshot(true);
    let spared = Spared::new(Some(&app), &procs);
    let groups = group(&procs, &spared);
    let open: Open = groups.iter().map(|g| (g.key.clone(), g.procs.iter().map(|i| procs[*i].ram).sum())).collect();
    let apps = running_apps(&procs, &groups, settings.capture.clips_enabled, PLAYING.load(Ordering::Relaxed));
    let listed: usize = groups.iter().filter(|g| apps.iter().any(|a| a.key == g.key)).map(|g| g.procs.len()).sum();
    AppScan {
        spared: procs.len().saturating_sub(listed),
        apps,
        startup: startup_apps(&open),
        before_game: settings.close_before_game,
        closed: CLOSED.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|r| r.label.clone()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proc(pid: u32, parent: u32, path: &str, start: u64) -> Proc {
        Proc {
            pid,
            parent: Some(parent),
            name: path.rsplit('\\').next().unwrap().to_lowercase(),
            exe: PathBuf::from(path),
            path: path.to_lowercase(),
            cmd: Vec::new(),
            start,
            ram: 100 * 1024 * 1024,
            cpu: 0.0,
        }
    }

    fn nothing_spared() -> Spared {
        Spared { pids: HashSet::new(), folders: vec![r"d:\games\foo\".into()] }
    }

    #[test]
    fn one_app_is_one_line() {
        let procs = [
            proc(10, 1, r"C:\Program Files\Google\Chrome\Application\chrome.exe", 5),
            proc(11, 10, r"C:\Program Files\Google\Chrome\Application\chrome.exe", 6),
            proc(20, 1, r"C:\Users\me\AppData\Local\Programs\Foo\app.exe", 5),
            proc(21, 20, r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\msedgewebview2.exe", 6),
            proc(22, 21, r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\msedgewebview2.exe", 7),
            // Windows' own, a web view of Windows, an anti-cheat, a game, Discord: never listed.
            proc(30, 1, r"C:\Windows\explorer.exe", 1),
            proc(31, 30, r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\msedgewebview2.exe", 7),
            proc(32, 1, r"C:\Program Files\Riot Vanguard\vgtray.exe", 1),
            proc(33, 1, r"D:\Games\Foo\foo.exe", 1),
            proc(35, 1, r"E:\SteamLibrary\steamapps\common\New Game\new.exe", 1),
            proc(36, 1, r"C:\Program Files\Epic Games\Fortnite\Binaries\EpicWebHelper.exe", 1),
            proc(37, 1, r"C:\Program Files\Git\usr\bin\bash.exe", 1),
            proc(38, 37, r"C:\Program Files\Git\usr\bin\ls.exe", 2),
            proc(34, 1, r"C:\Users\me\AppData\Local\Discord\app-1\Discord.exe", 1),
        ];
        let groups = group(&procs, &nothing_spared());
        let found: Vec<(&str, usize)> = groups.iter().map(|g| (g.key.as_str(), g.procs.len())).collect();
        assert_eq!(found, [("Google Chrome", 2), (r"c:\users\me\appdata\local\programs\foo", 3)]);
        let chrome = BTreeSet::from(["Google Chrome".to_string()]);
        let picked = targets(&procs, groups, &chrome, &HashSet::from([10]));
        assert_eq!(picked.len(), 1);
        assert_eq!(picked[0].roots, [(10, 5)]);
        assert_eq!(picked[0].reopen[0].args, "--restore-last-session");
        // It had no window: none when it comes back.
        let picked = targets(&procs, group(&procs, &nothing_spared()), &chrome, &HashSet::new());
        assert_eq!(picked[0].reopen[0].args, "--no-startup-window");
    }

    /// For real, on an Edge started beforehand with `--user-data-dir=…\edge-ferme
    /// --no-startup-window`: closed, opened again, closed.
    #[test]
    #[ignore]
    fn closes_and_opens_again() {
        let ours = || -> Vec<Proc> { snapshot(false).into_iter().filter(|p| p.cmd.iter().any(|a| a.contains("edge-ferme"))).collect() };
        let edge = BTreeSet::from(["Microsoft Edge".to_string()]);
        for round in 0..2 {
            let procs = ours();
            assert!(!procs.is_empty(), "round {round}: not running");
            if round == 1 {
                // Without a window it can't answer Windows: Kuro doesn't wait for it.
                let start = Instant::now();
                let root = procs.iter().min_by_key(|p| p.start).unwrap().pid;
                println!("asked nicely: {} in {:?}", crate::launcher_close::ask_to_quit(root, Duration::from_secs(3)), start.elapsed());
                assert!(start.elapsed() < Duration::from_secs(6));
            }
            let start = Instant::now();
            let groups = group(&procs, &Spared { pids: HashSet::new(), folders: Vec::new() });
            let (results, reopen) = close_all(targets(&procs, groups, &edge, &pids_with_window()), false);
            println!("{results:?} in {:?}, {} left, then: {}", start.elapsed(), ours().len(), reopen[0].args);
            assert!(results[0].closed);
            if round == 0 {
                assert!(reopen[0].open());
                std::thread::sleep(Duration::from_secs(5));
            }
        }
    }

    #[test]
    fn a_reused_number_is_not_a_parent() {
        let procs = [proc(10, 1, r"C:\a\a.exe", 50), proc(11, 10, r"C:\b\b.exe", 20)];
        let by_pid: HashMap<u32, &Proc> = procs.iter().map(|p| (p.pid, p)).collect();
        assert!(parent_of(&procs[1], &by_pid).is_none());
    }

    #[test]
    fn folders_of_apps() {
        assert_eq!(app_folder(r"c:\program files\foo\bin\x.exe"), r"c:\program files\foo");
        assert_eq!(app_folder(r"c:\users\me\appdata\local\programs\bar\x.exe"), r"c:\users\me\appdata\local\programs\bar");
        assert_eq!(app_folder(r"d:\tools\x\y.exe"), r"d:\tools\x");
    }

    #[test]
    fn startup_marks() {
        assert!(approved(None));
        assert!(approved(Some(&[2, 0])) && approved(Some(&[6])));
        assert!(!approved(Some(&[3, 0])) && !approved(Some(&[1])));
        assert_eq!(mark(true, SystemTime::now()), [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let off = mark(false, UNIX_EPOCH);
        assert_eq!((off.len(), off[0], approved(Some(&off))), (12, 3, false));
        assert_eq!(off[4..], 116_444_736_000_000_000u64.to_le_bytes());
    }

    #[test]
    fn startup_commands() {
        let program = |c: &str| program_of(c).to_string_lossy().into_owned();
        assert_eq!(program(r#""C:\A b\x.exe" --silent"#), r"C:\A b\x.exe");
        assert_eq!(program(r#"C:\D\Update.exe --processStart "Discord.exe" --a"#), r"C:\D\Discord.exe");
        assert_eq!(program(r"C:\D\Update.exe --processStart Discord.exe"), r"C:\D\Discord.exe");
        assert_eq!(expand("100% %NOPE_KURO% x"), "100% %NOPE_KURO% x");
        assert!(expand(r"%SystemRoot%\a").to_lowercase().ends_with(r"windows\a"));
        assert!(is_missing(Path::new(r"C:\nope-kuro\gone.exe")));
        assert!(!is_missing(Path::new("gone.exe")) && !is_missing(Path::new(r"Q:\x\gone.exe")));
    }

    #[test]
    fn arguments_survive() {
        assert_eq!(join_args(&["--a".into(), "b c".into()]), "--a \"b c\"");
    }

    #[test]
    fn apps_come_back_after_the_game() {
        let t = Instant::now();
        let at = |s| t + Duration::from_secs(s);
        let new = || Session { launched: t, seen: false, ended: None, closed: Vec::new() };
        let mut s = new();
        assert!(!s.over(false, at(60)) && !s.over(true, at(90)) && !s.over(false, at(500)));
        assert!(!s.over(true, at(510)) && !s.over(false, at(520)) && !s.over(false, at(530)));
        assert!(s.over(false, at(541)));
        assert!(new().over(false, at(601)));
    }

    /// For real, on a startup entry made for the test and removed after it.
    #[test]
    #[ignore]
    fn turns_a_startup_app_off_and_on() {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let run = hkcu.open_subkey_with_flags(RUN, KEY_READ | KEY_WRITE).unwrap();
        run.set_value("KuroSelfTest", &r#""C:\nope-kuro\gone.exe" --x"#).unwrap();
        let state = || startup_apps(&Open::new()).into_iter().find(|s| s.label.contains("KuroSelfTest") || s.id.ends_with(":KuroSelfTest"));
        let first = state();
        let id = first.as_ref().map(|s| s.id.clone()).unwrap_or_default();
        let off = set_startup_app(id.clone(), false).map(|()| state().map(|s| s.enabled));
        let on = set_startup_app(id, true).map(|()| state().map(|s| s.enabled));
        let _ = run.delete_value("KuroSelfTest");
        if let Ok(marks) = hkcu.open_subkey_with_flags(format!(r"{APPROVED}\Run"), KEY_WRITE) {
            let _ = marks.delete_value("KuroSelfTest");
        }
        println!("{first:?}");
        let first = first.unwrap();
        assert!(first.enabled && first.missing && !first.locked);
        assert_eq!((off, on), (Ok(Some(false)), Ok(Some(true))));
        assert!(state().is_none());
    }

    /// What this PC answers. Reads only.
    #[test]
    #[ignore]
    fn this_pc() {
        let procs = snapshot(true);
        let mut spared = Spared::new(None, &procs);
        spared.folders.extend(crate::commands::games_on_this_pc().iter().filter_map(|g| Some(g.install_dir.as_deref()?.replace('/', "\\").to_lowercase() + "\\")));
        let groups = group(&procs, &spared);
        let open: Open = groups.iter().map(|g| (g.key.clone(), g.procs.iter().map(|i| procs[*i].ram).sum())).collect();
        for a in running_apps(&procs, &groups, true, false) {
            println!("{:?} {:?} {} [{}] {} Mo {} % window={}", a.advice, a.kind, a.label, a.company, a.ram_mb, a.cpu, a.window);
        }
        for s in startup_apps(&open) {
            println!("{} {:?} {:?} {} [{}] {:?} locked={} missing={} {}", if s.enabled { "ON " } else { "off" }, s.advice, s.kind, s.label, s.company, s.ram_mb, s.locked, s.missing, s.id.split(':').next().unwrap());
        }
    }
}
