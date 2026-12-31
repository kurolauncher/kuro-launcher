use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
#[cfg(target_os = "windows")]
use std::sync::atomic::AtomicIsize;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::commands::detect_active_game_name;
use crate::models::{CaptureItem, CaptureSettings, ClipMarker, ReplayStatus, ShareLinkResult};
use crate::overlay;
use crate::storage::load_settings;

const SEGMENT_SECS: u32 = 3;

trait CommandNoWindow {
    fn no_window(&mut self) -> &mut Self;
}

impl CommandNoWindow for Command {
    fn no_window(&mut self) -> &mut Self {
        crate::platform::no_window(self)
    }
}

#[derive(Debug, Clone)]
struct PendingBookmark {
    recorded_at: SystemTime,
    label: String,
    kind: String,
}

struct ReplayState {
    child: Option<Child>,
    encoder: String,
    audio_active: bool,
    mic_active: bool,
    audio_device: String,
    /// Sound was asked for (and possible), whether or not it was obtained.
    audio_wanted: bool,
    buffer_dir: Option<PathBuf>,
    active_game: Option<String>,
    last_error: Option<String>,
    last_event: Option<String>,
    bookmarks: Vec<PendingBookmark>,
}

impl Default for ReplayState {
    fn default() -> Self {
        Self {
            child: None,
            encoder: String::new(),
            audio_active: false,
            mic_active: false,
            audio_device: String::new(),
            audio_wanted: false,
            buffer_dir: None,
            active_game: None,
            last_error: None,
            last_event: None,
            bookmarks: Vec::new(),
        }
    }
}

#[derive(Default)]
struct HotkeyRegistry {
    clip_shortcut: Option<Shortcut>,
    screenshot_shortcut: Option<Shortcut>,
    bookmark_shortcut: Option<Shortcut>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct CaptureMetaEntry {
    game_name: Option<String>,
    auto_captured: bool,
    trigger_label: Option<String>,
    #[serde(default)]
    pinned: bool,
    #[serde(default)]
    custom_title: Option<String>,
    #[serde(default)]
    markers: Vec<ClipMarker>,
    /// When the footage starts (unix seconds). Set only when the markers are
    /// at the very moment of the events: what a reel can be cut from.
    #[serde(default)]
    footage_start: Option<f64>,
}

fn unix_secs(t: SystemTime) -> f64 {
    t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64()
}

static REPLAY_STATE: OnceLock<Mutex<ReplayState>> = OnceLock::new();
static HOTKEY_REGISTRY: OnceLock<Mutex<HotkeyRegistry>> = OnceLock::new();
static EXPORT_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static FILE_SEQ: AtomicU64 = AtomicU64::new(1);
/// Serialises replay starts: auto-start and the game watcher can ask at the
/// same time, and two ffmpeg would then record into the same buffer.
static START_LOCK: Mutex<()> = Mutex::new(());
/// Clips saved since the current match started (all / automatic).
static MATCH_CLIPS: AtomicU32 = AtomicU32::new(0);
static MATCH_AUTO_CLIPS: AtomicU32 = AtomicU32::new(0);

/// Clips saved since the last call (all, automatic), resetting the counters.
pub fn take_match_clip_counts() -> (u32, u32) {
    (MATCH_CLIPS.swap(0, Ordering::Relaxed), MATCH_AUTO_CLIPS.swap(0, Ordering::Relaxed))
}
/// Label of the last pipeline that recorded successfully, tried first next time.
/// The user pressed "Record now": keeps going without a game.
static MANUAL: AtomicBool = AtomicBool::new(false);
/// "Test my clips" is running.
static TESTING: AtomicBool = AtomicBool::new(false);

pub fn set_manual_recording(on: bool) {
    MANUAL.store(on, Ordering::SeqCst);
}

/// Recording was asked for by hand (or by the clip test), game or not.
pub fn wanted_without_game() -> bool {
    MANUAL.load(Ordering::SeqCst) || TESTING.load(Ordering::SeqCst)
}

static LAST_GOOD_PIPELINE: Mutex<Option<String>> = Mutex::new(None);

fn state_mutex() -> &'static Mutex<ReplayState> {
    REPLAY_STATE.get_or_init(|| Mutex::new(ReplayState::default()))
}

fn hotkey_mutex() -> &'static Mutex<HotkeyRegistry> {
    HOTKEY_REGISTRY.get_or_init(|| Mutex::new(HotkeyRegistry::default()))
}

fn export_lock() -> &'static Mutex<()> {
    EXPORT_LOCK.get_or_init(|| Mutex::new(()))
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Clone, Serialize)]
struct CaptureNoticePayload {
    message: String,
    kind: String,
    play_sound: bool,
}

pub fn set_active_game_telemetry(game_name: Option<String>) {
    let mut guard = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
    guard.active_game = game_name;
}

pub fn record_engine_event(event: String) {
    let mut guard = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
    guard.last_event = Some(event);
}

/// Renames an auto-clip (its label), e.g. a "Double Kill" that Riot's match
/// record shows was a 3K.
pub fn set_clip_label(app: &AppHandle, path: &str, label: &str) {
    let (Ok(dir), Some(name)) = (captures_dir(app), Path::new(path).file_name().map(|n| n.to_string_lossy().to_string())) else {
        return;
    };
    update_meta(&dir, |map| {
        if let Some(entry) = map.get_mut(&name) {
            entry.trigger_label = Some(label.to_string());
        }
    });
}

/// A yellow marker at the exact moment of a game event (each kill of a
/// streak), shown on the timeline of every clip covering it. No notification.
pub fn add_event_marker(app: &AppHandle, label: &str, at: SystemTime) {
    let keep_window = Duration::from_secs(buffer_secs(load_settings(app).capture.replay_duration) as u64 + 20);
    let mut guard = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
    guard.bookmarks.push(PendingBookmark { recorded_at: at, label: label.to_string(), kind: "autoclip".to_string() });
    guard
        .bookmarks
        .retain(|b| b.recorded_at.elapsed().map(|d| d <= keep_window).unwrap_or(true));
    drop(guard);
    mark_saved_clips(app, label, at);
}

pub fn add_timeline_bookmark(app: &AppHandle, label: Option<String>, kind: &str) {
    add_timeline_bookmark_at(app, label, kind, SystemTime::now());
}

/// `at`: the moment meant, when it is not now (a voice command takes a second to be understood).
pub fn add_timeline_bookmark_at(app: &AppHandle, label: Option<String>, kind: &str, at: SystemTime) {
    let keep_window = Duration::from_secs(buffer_secs(load_settings(app).capture.replay_duration) as u64 + 20);
    let final_label = label
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| crate::tr!("Marqueur", "Bookmark"));

    let mut guard = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
    guard.bookmarks.push(PendingBookmark {
        recorded_at: at,
        label: final_label.clone(),
        kind: kind.to_string(),
    });
    guard
        .bookmarks
        .retain(|b| b.recorded_at.elapsed().map(|d| d <= keep_window).unwrap_or(false));
    guard.last_event = Some(crate::tr!("Marqueur posé ({final_label})", "Bookmark placed ({final_label})"));
    let game_sub = guard.active_game.clone().unwrap_or_else(|| "Session active".to_string());
    drop(guard);

    overlay::show_overlay_notification(
        app,
        "bookmark",
        crate::tr!("Marqueur posé · {final_label}", "Bookmark placed · {final_label}"),
        game_sub,
    );
}

pub fn captures_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let settings = load_settings(app);
    let custom = settings.capture.custom_captures_dir.trim();
    if !custom.is_empty() {
        let dir = PathBuf::from(custom);
        if fs::create_dir_all(&dir).is_ok() {
            return Ok(dir);
        }
    }

    let base = app
        .path()
        .app_local_data_dir()
        .map_err(|e| crate::tr!("Impossible d'accéder au dossier local: {e}", "Can't access the local folder: {e}"))?;
    let dir = base.join("captures");
    fs::create_dir_all(&dir)
        .map_err(|e| crate::tr!("Impossible de créer le dossier captures: {e}", "Can't create the captures folder: {e}"))?;
    Ok(dir)
}

pub fn buffer_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = captures_dir(app)?.join(".buffer");
    fs::create_dir_all(&dir)
        .map_err(|e| crate::tr!("Impossible de créer le dossier buffer: {e}", "Can't create the buffer folder: {e}"))?;
    Ok(dir)
}

fn load_meta_map(dir: &Path) -> HashMap<String, CaptureMetaEntry> {
    let path = dir.join("captures_meta.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_meta_map(dir: &Path, map: &HashMap<String, CaptureMetaEntry>) {
    if let Ok(json) = serde_json::to_string_pretty(map) {
        let _ = fs::write(dir.join("captures_meta.json"), json);
    }
}

/// Reads, changes and writes the clip details in one go: clips and bookmarks
/// are saved from several threads.
fn update_meta(dir: &Path, change: impl FnOnce(&mut HashMap<String, CaptureMetaEntry>)) {
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut map = load_meta_map(dir);
    change(&mut map);
    save_meta_map(dir, &map);
}

fn save_meta_entry(dir: &Path, filename: &str, entry: CaptureMetaEntry) {
    update_meta(dir, |map| {
        map.insert(filename.to_string(), entry);
    });
}

fn remove_meta_entry(dir: &Path, filename: &str) {
    update_meta(dir, |map| {
        map.remove(filename);
    });
}

/// Probing spawns a process, and replay status is polled during games: a hit
/// is remembered for good, a miss is retried every 30s (ffmpeg may get installed).
static FFMPEG_PROBE: Mutex<Option<(bool, Instant)>> = Mutex::new(None);

pub fn is_ffmpeg_available() -> bool {
    let mut probe = FFMPEG_PROBE.lock().unwrap_or_else(|e| e.into_inner());
    match *probe {
        Some((true, _)) => return true,
        Some((false, at)) if at.elapsed() < Duration::from_secs(30) => return false,
        _ => {}
    }
    let ok = Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .no_window()
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    *probe = Some((ok, Instant::now()));
    ok
}

/// Discovers all DirectShow audio capture devices available on Windows.
#[cfg(target_os = "windows")]
pub fn list_audio_devices() -> Vec<String> {
    let Ok(output) = Command::new("ffmpeg")
        .args(["-hide_banner", "-list_devices", "true", "-f", "dshow", "-i", "dummy"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .no_window()
        .output()
    else {
        return Vec::new();
    };

    let stderr = String::from_utf8_lossy(&output.stderr);
    let mut devices = Vec::new();
    for line in stderr.lines() {
        if !line.contains("(audio)") {
            continue;
        }
        if let Some(first_q) = line.find('"') {
            let rest = &line[first_q + 1..];
            if let Some(second_q) = rest.find('"') {
                let name = rest[..second_q].trim().to_string();
                if !name.is_empty() && !devices.contains(&name) {
                    devices.push(name);
                }
            }
        }
    }
    devices
}

#[cfg(target_os = "linux")]
pub fn list_audio_devices() -> Vec<String> {
    let Ok(output) = Command::new("pactl")
        .args(["list", "short", "sources"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    let mut devices: Vec<String> = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some(name) = line.split('\t').nth(1) {
            let name = name.trim();
            if !name.is_empty() && !devices.iter().any(|d| d == name) {
                devices.push(name.to_string());
            }
        }
    }
    devices
}

#[cfg(all(not(target_os = "windows"), not(target_os = "linux")))]
pub fn list_audio_devices() -> Vec<String> {
    Vec::new()
}

#[cfg(target_os = "linux")]
fn default_sink_monitor() -> Option<String> {
    let out = Command::new("pactl")
        .arg("get-default-sink")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let sink = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if sink.is_empty() {
        None
    } else {
        Some(format!("{sink}.monitor"))
    }
}

/// ffmpeg input args for the desktop video source.
#[cfg(not(target_os = "windows"))]
fn video_input_args(fps: &str, draw_mouse: &str) -> Vec<String> {
    #[cfg(target_os = "linux")]
    {
        let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
        let mut args: Vec<String> = vec!["-f".into(), "x11grab".into()];
        args.extend(input_queue_args("256"));
        args.extend(["-framerate".into(), fps.into(), "-draw_mouse".into(), draw_mouse.into()]);
        // Only the primary monitor: the whole X screen spans every monitor
        // (5120 px wide for two 1440p ones), too wide for GPU encoders and heavy for x264.
        let source = match primary_monitor() {
            Some((w, h, x, y)) => {
                args.extend(["-video_size".into(), format!("{w}x{h}")]);
                format!("{display}+{x},{y}")
            }
            None => display,
        };
        args.extend(["-i".into(), source]);
        return args;
    }
    // macOS: the main display through AVFoundation (gdigrab is Windows-only).
    #[cfg(target_os = "macos")]
    {
        let mut args: Vec<String> = vec!["-f".into(), "avfoundation".into()];
        args.extend(input_queue_args("256"));
        args.extend([
            "-framerate".into(),
            fps.into(),
            "-capture_cursor".into(),
            draw_mouse.into(),
            "-i".into(),
            "Capture screen 0:none".into(),
        ]);
        args
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let mut args: Vec<String> = vec!["-f".into(), "gdigrab".into()];
        args.extend(input_queue_args("256"));
        args.extend([
            "-framerate".into(),
            fps.into(),
            "-draw_mouse".into(),
            draw_mouse.into(),
            "-i".into(),
            "desktop".into(),
        ]);
        args
    }
}

static INPUT_QUEUE_SUPPORTED: Mutex<Option<bool>> = Mutex::new(None);

/// `-thread_queue_size` for an input, when this ffmpeg still takes it there
/// (FFmpeg 9 made it a muxer-only option and rejects it before `-i`).
fn input_queue_args(size: &str) -> Vec<String> {
    let mut cached = INPUT_QUEUE_SUPPORTED.lock().unwrap_or_else(|e| e.into_inner());
    let supported = *cached.get_or_insert_with(|| {
        Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-thread_queue_size", "8", "-f", "lavfi", "-i", "nullsrc", "-frames:v", "1", "-f", "null", "-"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .no_window()
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    });
    if supported {
        vec!["-thread_queue_size".into(), size.into()]
    } else {
        Vec::new()
    }
}

/// ffmpeg input args for one audio capture device (DirectShow on Windows, PulseAudio/PipeWire on Linux).
fn audio_input_args(device: &str) -> Vec<String> {
    #[cfg(target_os = "windows")]
    if device == SYSTEM_SOUND {
        return crate::system_sound::ffmpeg_input();
    }
    #[cfg(target_os = "linux")]
    {
        let mut args = input_queue_args("512");
        args.extend(["-f".into(), "pulse".into(), "-i".into(), device.to_string()]);
        args
    }
    #[cfg(not(target_os = "linux"))]
    {
        let mut args: Vec<String> = vec!["-f".into(), "dshow".into()];
        args.extend(input_queue_args("512"));
        args.extend([
            "-audio_buffer_size".into(),
            "50".into(),
            "-i".into(),
            format!("audio={device}"),
        ]);
        args
    }
}

/// Windows' own sound (system_sound.rs), instead of a DirectShow device.
#[cfg(target_os = "windows")]
const SYSTEM_SOUND: &str = "auto";

fn resolve_system_audio_device(requested: &str, available: &[String]) -> Option<String> {
    let req = requested.trim();
    if req.eq_ignore_ascii_case("none") {
        return None;
    }
    // "Auto", or a chosen device that is gone.
    #[cfg(target_os = "windows")]
    if !available.iter().any(|d| d.eq_ignore_ascii_case(req)) {
        return Some(SYSTEM_SOUND.to_string());
    }
    if available.is_empty() {
        return None;
    }

    if !req.is_empty() && !req.eq_ignore_ascii_case("auto") {
        return available
            .iter()
            .find(|d| d.eq_ignore_ascii_case(req))
            .cloned();
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(mon) = default_sink_monitor() {
            if available.iter().any(|d| d == &mon) {
                return Some(mon);
            }
        }
        if let Some(found) = available.iter().find(|d| d.ends_with(".monitor")) {
            return Some(found.clone());
        }
    }

    let priorities = [
        "virtual-audio-capturer",
        "stereo mix",
        "mixage stéréo",
        "what u hear",
        "cable output",
        "voicemeeter out 1",
    ];
    for needle in priorities {
        if let Some(found) = available
            .iter()
            .find(|d| d.to_ascii_lowercase().contains(needle))
        {
            return Some(found.clone());
        }
    }
    None
}

fn resolve_mic_device(requested: &str, available: &[String], sys_dev: Option<&str>) -> Option<String> {
    let req = requested.trim();
    if req.is_empty() || req.eq_ignore_ascii_case("none") || available.is_empty() {
        return None;
    }
    let found = available
        .iter()
        .find(|d| d.eq_ignore_ascii_case(req))
        .cloned()?;
    if sys_dev.map(|s| s.eq_ignore_ascii_case(&found)).unwrap_or(false) {
        return None;
    }
    Some(found)
}

fn clear_buffer_ts(dir: &Path) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("ts") {
                let _ = fs::remove_file(path);
            }
        }
    }
}

fn count_valid_ts_segments(dir: &Path) -> u32 {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|e| {
            let p = e.path();
            p.extension().and_then(|ext| ext.to_str()) == Some("ts")
                && e.metadata().map(|m| m.len() > 2048).unwrap_or(false)
        })
        .count() as u32
}

pub fn get_replay_status(app: &AppHandle) -> ReplayStatus {
    let available = is_ffmpeg_available();
    let cap_cfg = load_settings(app).capture;

    let mut guard = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
    let mut active = false;
    if let Some(child) = guard.child.as_mut() {
        match child.try_wait() {
            Ok(None) => active = true,
            _ => {
                guard.child = None;
                guard.encoder.clear();
                guard.audio_active = false;
                guard.mic_active = false;
                guard.audio_wanted = false;
                guard.audio_device.clear();
            }
        }
    }

    let buffered_secs = if active {
        if let Some(dir) = &guard.buffer_dir {
            (count_valid_ts_segments(dir) * SEGMENT_SECS).min(cap_cfg.replay_duration)
        } else {
            0
        }
    } else {
        0
    };

    ReplayStatus {
        active,
        encoder: guard.encoder.clone(),
        ffmpeg_available: available,
        replay_duration: cap_cfg.replay_duration,
        fps: cap_cfg.fps,
        clip_hotkey: cap_cfg.clip_hotkey,
        screenshot_hotkey: cap_cfg.screenshot_hotkey,
        bookmark_hotkey: cap_cfg.bookmark_hotkey,
        buffered_secs,
        audio_active: guard.audio_active,
        mic_active: guard.mic_active,
        audio_device: guard.audio_device.clone(),
        audio_missing: active && guard.audio_wanted && !guard.audio_active,
        clips_enabled: cap_cfg.clips_enabled,
        manual: MANUAL.load(Ordering::SeqCst),
        active_game: guard.active_game.clone(),
        last_error: guard.last_error.clone(),
        last_event: guard.last_event.clone(),
    }
}

pub fn stop_replay_buffer_process() {
    let mut guard = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(mut child) = guard.child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    guard.encoder.clear();
    guard.audio_active = false;
    guard.mic_active = false;
    guard.audio_wanted = false;
    guard.audio_device.clear();
    guard.bookmarks.clear();
    if let Some(dir) = &guard.buffer_dir {
        clear_buffer_ts(dir);
    }
}

pub fn stop_replay_buffer(app: &AppHandle) -> ReplayStatus {
    stop_replay_buffer_process();
    get_replay_status(app)
}

fn quality_cq(quality: &str) -> &'static str {
    match quality {
        "high" => "19",
        "low" => "28",
        _ => "23",
    }
}

struct PipelineSpec {
    label: String,
    /// The device giving the PC's sound.
    sys: Option<String>,
    has_audio: bool,
    has_mic: bool,
    args: Vec<String>,
}

fn encoder_candidates_for_codec(codec: &str, cq: &str) -> Vec<(&'static str, &'static str, Vec<String>)> {
    let mut list: Vec<(&'static str, &'static str, Vec<String>)> = Vec::new();
    match codec {
        "av1" => {
            list.push((
                "AV1 NVENC",
                "nvenc",
                vec![
                    "-c:v".into(),
                    "av1_nvenc".into(),
                    "-preset".into(),
                    "p1".into(),
                    "-tune".into(),
                    "ll".into(),
                    "-rc".into(),
                    "vbr".into(),
                    "-cq".into(),
                    cq.into(),
                ],
            ));
            list.push((
                "AV1 QSV",
                "qsv",
                vec![
                    "-c:v".into(),
                    "av1_qsv".into(),
                    "-preset".into(),
                    "veryfast".into(),
                    "-global_quality".into(),
                    cq.into(),
                ],
            ));
            list.push((
                "AV1 AMF",
                "amf",
                vec![
                    "-c:v".into(),
                    "av1_amf".into(),
                    "-quality".into(),
                    "speed".into(),
                ],
            ));
        }
        "hevc" => {
            list.push((
                "HEVC NVENC",
                "nvenc",
                vec![
                    "-c:v".into(),
                    "hevc_nvenc".into(),
                    "-preset".into(),
                    "p1".into(),
                    "-tune".into(),
                    "ll".into(),
                    "-rc".into(),
                    "vbr".into(),
                    "-cq".into(),
                    cq.into(),
                    "-bf".into(),
                    "0".into(),
                ],
            ));
            list.push((
                "HEVC QSV",
                "qsv",
                vec![
                    "-c:v".into(),
                    "hevc_qsv".into(),
                    "-preset".into(),
                    "veryfast".into(),
                    "-global_quality".into(),
                    cq.into(),
                ],
            ));
            list.push((
                "HEVC AMF",
                "amf",
                vec![
                    "-c:v".into(),
                    "hevc_amf".into(),
                    "-quality".into(),
                    "speed".into(),
                ],
            ));
        }
        _ => {}
    }

    // Universal H.264 hardware/software chain always included as reliable target & fallback
    list.push((
        "NVENC",
        "nvenc",
        vec![
            "-c:v".into(),
            "h264_nvenc".into(),
            "-preset".into(),
            "p1".into(),
            "-tune".into(),
            "ll".into(),
            "-rc".into(),
            "vbr".into(),
            "-cq".into(),
            cq.into(),
            "-bf".into(),
            "0".into(),
        ],
    ));
    list.push((
        "QSV",
        "qsv",
        vec![
            "-c:v".into(),
            "h264_qsv".into(),
            "-preset".into(),
            "veryfast".into(),
            "-global_quality".into(),
            cq.into(),
        ],
    ));
    list.push((
        "AMF",
        "amf",
        vec![
            "-c:v".into(),
            "h264_amf".into(),
            "-quality".into(),
            "speed".into(),
        ],
    ));
    // Linux AMD / Intel (and NVIDIA through nvidia-vaapi-driver): the GPU's VAAPI encoder.
    #[cfg(target_os = "linux")]
    {
        let vaapi = |label: &'static str, enc: &str| (label, "vaapi", vec!["-c:v".into(), enc.into(), "-qp".into(), cq.into(), "-bf".into(), "0".into()]);
        match codec {
            "av1" => list.push(vaapi("AV1 VAAPI", "av1_vaapi")),
            "hevc" => list.push(vaapi("HEVC VAAPI", "hevc_vaapi")),
            _ => {}
        }
        list.push(vaapi("VAAPI", "h264_vaapi"));
    }
    // macOS: Apple's hardware encoder (VideoToolbox), real-time mode.
    #[cfg(target_os = "macos")]
    {
        let vt = |label: &'static str, enc: &str| (label, "videotoolbox", vec!["-c:v".into(), enc.into(), "-realtime".into(), "1".into(), "-b:v".into(), "12M".into()]);
        if codec == "hevc" {
            list.push(vt("HEVC VideoToolbox", "hevc_videotoolbox"));
        }
        list.push(vt("VideoToolbox", "h264_videotoolbox"));
    }
    list.push((
        "x264",
        "x264",
        vec![
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            "ultrafast".into(),
            "-tune".into(),
            "zerolatency".into(),
            "-crf".into(),
            cq.into(),
        ],
    ));
    // Quality decides, up to a ceiling: a very busy scene can't make huge clips.
    for (_, _, args) in list.iter_mut().filter(|e| e.1 == "nvenc") {
        args.extend(["-maxrate", "50M", "-bufsize", "100M"].map(String::from));
    }
    list
}

#[cfg(target_os = "windows")]
fn primary_screen_height() -> Option<u32> {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CYSCREEN};
    let h = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    u32::try_from(h).ok().filter(|h| *h > 0)
}

#[cfg(target_os = "linux")]
fn primary_screen_height() -> Option<u32> {
    primary_monitor().map(|(_, h, _, _)| h)
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn primary_screen_height() -> Option<u32> {
    None
}

/// (width, height, x, y) of the primary monitor, from `xrandr --listmonitors`.
#[cfg(target_os = "linux")]
fn primary_monitor() -> Option<(u32, u32, i32, i32)> {
    let out = Command::new("xrandr").arg("--listmonitors").stderr(Stdio::null()).output().ok()?;
    parse_primary_monitor(&String::from_utf8_lossy(&out.stdout))
}

/// " 0: +*DP-3 2560/600x1440/330+0+0  DP-3": the `*` marks the primary one;
/// falls back to the first monitor.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn parse_primary_monitor(raw: &str) -> Option<(u32, u32, i32, i32)> {
    let monitors: Vec<(bool, &str)> = raw
        .lines()
        .filter_map(|l| {
            let mut parts = l.split_whitespace();
            parts.next().filter(|idx| idx.ends_with(':'))?;
            let name = parts.next()?;
            Some((name.contains('*'), parts.next()?))
        })
        .collect();
    let geom = monitors.iter().find(|(p, _)| *p).or(monitors.first())?.1;
    let (size, pos) = geom.split_once('+')?;
    let (w, h) = size.split_once('x')?;
    let (x, y) = pos.split_once('+')?;
    let num = |v: &str| v.split('/').next()?.parse::<u32>().ok();
    Some((num(w)?, num(h)?, x.parse().ok()?, y.parse().ok()?))
}

/// First DRM render node, for VAAPI encoding.
#[cfg(target_os = "linux")]
fn vaapi_device() -> Option<String> {
    let mut nodes: Vec<String> = fs::read_dir("/dev/dri")
        .ok()?
        .flatten()
        .map(|e| e.path().to_string_lossy().to_string())
        .filter(|p| p.contains("renderD"))
        .collect();
    nodes.sort();
    nodes.into_iter().next()
}

/// For a copy: the picture and every sound track (ffmpeg keeps one by default).
/// The names show in editing software; without the extra tracks they do nothing.
const EVERY_TRACK: [&str; 8] = [
    "-map", "0:v:0", "-map", "0:a?",
    "-metadata:s:a:1", "handler_name=PC", "-metadata:s:a:2", "handler_name=Micro",
];

/// Audio part of the filter graph: `(input args, filter chains, output maps)`.
/// `first_idx` is the ffmpeg input index the first audio device will get.
fn audio_graph(
    first_idx: usize,
    sys: Option<&str>,
    mic: Option<&str>,
    mic_ns: bool,
    separate: bool,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mic_filter = if mic_ns { ",highpass=f=80,afftdn=nf=-25" } else { "" };
    // async=1000: a USB mic's clock drifts (up to 360 ms an hour), stretched
    // back a little at a time. async=1 only acts past 100 ms, with a jump.
    let norm = "aresample=async=1000:first_pts=0,aformat=channel_layouts=stereo";
    // The microphone first: it takes a while to open, and the PC's sound must
    // start as close as possible to the first frame.
    let mut inputs = Vec::new();
    let mut next_idx = first_idx;
    let mut add = |device: &str| {
        inputs.extend(audio_input_args(device));
        next_idx += 1;
        next_idx - 1
    };
    let mic_idx = mic.map(&mut add);
    let sys_idx = sys.map(&mut add);

    // The mix stays the first track: players and Discord only play that one.
    let mut tracks = vec!["[aout]"];
    let chain = match (sys_idx, mic_idx) {
        (Some(si), Some(mi)) if separate => {
            tracks.extend(["[st]", "[mt]"]);
            format!(
                "[{si}:a]{norm},asplit=2[sa][st];[{mi}:a]{norm}{mic_filter},asplit=2[ma][mt];[sa][ma]amix=inputs=2:duration=longest:dropout_transition=0[aout]"
            )
        }
        (Some(si), Some(mi)) => format!(
            "[{si}:a]{norm}[sa];[{mi}:a]{norm}{mic_filter}[ma];[sa][ma]amix=inputs=2:duration=longest:dropout_transition=0[aout]"
        ),
        (Some(si), None) => format!("[{si}:a]{norm}[aout]"),
        (None, Some(mi)) => format!("[{mi}:a]{norm}{mic_filter}[aout]"),
        (None, None) => return (inputs, Vec::new(), Vec::new()),
    };
    let maps = tracks
        .into_iter()
        .flat_map(|t| ["-map", t])
        .chain(["-c:a", "aac", "-b:a", "160k", "-ac", "2"])
        .map(str::to_string)
        .collect();
    (inputs, vec![chain], maps)
}

/// The game's window to record, and the height to scale it to.
#[derive(Clone, Copy)]
struct GameWindow {
    hwnd: isize,
    size: (u32, u32),
    height: Option<u32>,
}

/// Recording the game's own window (Windows Graphics Capture): the same smooth
/// picture as the screen, scaling included, for about an eighth of the CPU, and
/// nothing else on screen gets in the clip. NVIDIA only: an Intel chip lost a
/// third of the frames, AMD is untested.
#[cfg(target_os = "windows")]
fn window_pipeline_chain(w: &GameWindow, fps: u32, draw_mouse: &str) -> String {
    let scale = match w.height.filter(|h| *h < w.size.1) {
        Some(h) => {
            let width = (w.size.0 * h / w.size.1) & !1;
            format!(":width={width}:height={h}")
        }
        None => String::new(),
    };
    // The clip keeps its size when the game changes resolution.
    format!("gfxcapture=hwnd={}:max_framerate={fps}:capture_cursor={draw_mouse}:resize_mode=scale_aspect{scale}", w.hwnd)
}

const WINDOW_LABEL: &str = "WGC";
/// The window this didn't work with: the screen is recorded instead.
#[cfg(target_os = "windows")]
static WINDOW_REFUSED: AtomicIsize = AtomicIsize::new(0);

/// The window being recorded.
#[cfg(target_os = "windows")]
static WINDOW_RECORDED: AtomicIsize = AtomicIsize::new(0);

/// Recording started before the game had its window, or the game opened another
/// one: start over on it, once. Without a game, back to the screen when the
/// player records it (`desktop`).
#[cfg(target_os = "windows")]
pub fn follow_game_window(app: &AppHandle, playing: bool, desktop: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::IsWindow;
    static SEEN: AtomicIsize = AtomicIsize::new(0);
    let status = get_replay_status(app);
    if !status.active || !status.encoder.contains("NVENC") {
        return;
    }
    let on_window = status.encoder.starts_with(WINDOW_LABEL);
    if on_window && unsafe { IsWindow(HWND(WINDOW_RECORDED.load(Ordering::Relaxed) as *mut _)) }.as_bool() {
        return;
    }
    if !playing {
        // The game is over. Its last moments stay in the buffer otherwise.
        if on_window && desktop {
            stop_replay_buffer_process();
            let _ = start_replay_buffer(app);
        }
        return;
    }
    let Some((hwnd, _, _)) = crate::focus_log::game_window() else { return };
    // In front twice in a row (5 s apart): not a window passing by.
    if hwnd == WINDOW_REFUSED.load(Ordering::Relaxed) || SEEN.swap(hwnd, Ordering::Relaxed) != hwnd {
        return;
    }
    stop_replay_buffer_process();
    let _ = start_replay_buffer(app);
    let _ = app.emit("replay-status-changed", get_replay_status(app));
}

/// Every capture pipeline worth trying, best first. On Windows:
/// 0. The game's window alone, on NVIDIA cards (see `window_pipeline_chain`).
/// 1. Desktop Duplication straight into the GPU encoder (zero-copy: frames never
///    leave VRAM, the Medal/ShadowPlay approach, near-zero CPU cost).
/// 2. Desktop Duplication with a CPU round-trip (needed for downscaling).
/// 3. GDI grab (legacy, slow; last resort).
///
/// Each is offered with system+mic audio, then system only, then video only, so
/// an audio driver problem never prevents recording.
fn build_video_pipelines(
    fps: u32,
    codec: &str,
    draw_mouse: &str,
    cq: &str,
    scale_opt: Option<&str>,
    sys_audio: Option<&str>,
    mic_audio: Option<&str>,
    mic_ns: bool,
    separate: bool,
    window: Option<GameWindow>,
) -> Vec<PipelineSpec> {
    #[cfg(not(target_os = "windows"))]
    let _ = window;
    #[cfg(not(target_os = "windows"))]
    let fps_str = fps.to_string();
    let encoders = encoder_candidates_for_codec(codec, cq);
    let mut out = Vec::new();

    let append_audio_mode = |list: &mut Vec<PipelineSpec>, sys: Option<&str>, mic: Option<&str>| {
        let has_audio = sys.is_some() || mic.is_some();
        let has_mic = mic.is_some();

        #[cfg(target_os = "windows")]
        {
            let dda = format!("ddagrab=framerate={fps}:draw_mouse={draw_mouse}");
            let mut push = |device: &[&str], label: String, video_chain: String, enc_args: &Vec<String>| {
                let (inputs, mut fc_parts, maps) = audio_graph(0, sys, mic, mic_ns, separate);
                fc_parts.insert(0, format!("{video_chain},setpts=PTS-STARTPTS[vout]"));
                let mut args: Vec<String> = device.iter().map(|a| a.to_string()).collect();
                args.extend(inputs);
                args.extend(["-filter_complex".into(), fc_parts.join(";")]);
                args.extend(["-map".into(), "[vout]".into()]);
                args.extend(maps);
                args.extend(enc_args.iter().cloned());
                list.push(PipelineSpec { label, sys: sys.map(str::to_string), has_audio, has_mic, args });
            };

            // 0) By brand: the order of the graphics cards changes.
            if let (Some(w), Some((enc_label, _, enc_args))) = (&window, encoders.iter().find(|e| e.1 == "nvenc")) {
                let device = ["-init_hw_device", "d3d11va=d:,vendor_id=0x10de", "-filter_hw_device", "d"];
                let mut args = enc_args.clone();
                // No new frame while the game is minimized: a gap, not a burst after it.
                args.extend(["-fps_mode".into(), "vfr".into()]);
                push(&device, format!("{WINDOW_LABEL}+{enc_label}"), window_pipeline_chain(w, fps, draw_mouse), &args);
            }
            let mut push_dda = |label: String, video_chain: String, enc_args: &Vec<String>| {
                push(&["-init_hw_device", "d3d11va"], label, video_chain, enc_args)
            };

            // 1) Zero-copy: NVENC and AMF take D3D11 textures directly; QSV maps them.
            if scale_opt.is_none() {
                for (enc_label, family, enc_args) in &encoders {
                    let chain = match *family {
                        "nvenc" | "amf" => dda.clone(),
                        "qsv" => format!("{dda},hwmap=derive_device=qsv,format=qsv"),
                        _ => continue,
                    };
                    push_dda(format!("DDA+{enc_label} zero-copy"), chain, enc_args);
                }
            }

            // 2) DDA with a CPU round-trip, for downscaling or encoders refusing GPU frames.
            for (enc_label, family, enc_args) in &encoders {
                if *family == "x264" {
                    continue;
                }
                let pix = if *family == "qsv" { "nv12" } else { "yuv420p" };
                let scale = scale_opt.map(|sc| format!("{sc},")).unwrap_or_default();
                let chain = format!("{dda},hwdownload,format=bgra,{scale}format={pix}");
                push_dda(format!("DDA+{enc_label}"), chain, enc_args);
            }

            // 3) No hardware encoder: software x264 at full resolution and 60 fps
            //    takes the CPU a game needs. Kept light instead: 30 fps, at most
            //    720p, 2 threads.
            if let Some((_, _, x264)) = encoders.iter().find(|e| e.1 == "x264") {
                let chain = format!(
                    "ddagrab=framerate=30:draw_mouse={draw_mouse},hwdownload,format=bgra,scale=-2:'min(720,ih)',format=yuv420p"
                );
                let mut args = x264.clone();
                args.extend(["-threads".into(), "2".into()]);
                push_dda("DDA+x264 light".to_string(), chain, &args);
            }
        }

        // 4) x11grab (Linux) / gdigrab elsewhere. Never on Windows: GDI copies
        //    every frame through the CPU and halves a game's frame rate.
        #[cfg(not(target_os = "windows"))]
        for (enc_label, family, enc_args) in &encoders {
            let mut args = Vec::new();
            let mut upload = "";
            if *family == "vaapi" {
                #[cfg(target_os = "linux")]
                let device = vaapi_device();
                #[cfg(not(target_os = "linux"))]
                let device: Option<String> = None;
                let Some(device) = device else { continue };
                args.extend(["-vaapi_device".into(), device]);
                upload = ",hwupload";
            }
            // Software x264 at full size and frame rate takes the CPU a game
            // needs: kept light like on Windows (30 fps, at most 720p, 2 threads).
            let light = *family == "x264";
            let input_fps = if light { fps_str.parse::<u32>().unwrap_or(30).min(30).to_string() } else { fps_str.clone() };
            args.extend(video_input_args(&input_fps, draw_mouse));
            let (inputs, mut fc_parts, maps) = audio_graph(1, sys, mic, mic_ns, separate);
            args.extend(inputs);
            let pix = if matches!(*family, "qsv" | "vaapi") { "nv12" } else { "yuv420p" };
            let scale = if light {
                "scale=-2:'min(720,ih)',".to_string()
            } else {
                scale_opt.map(|sc| format!("{sc},")).unwrap_or_default()
            };
            fc_parts.insert(0, format!("[0:v]{scale}format={pix}{upload},setpts=PTS-STARTPTS[vout]"));
            args.extend(["-filter_complex".into(), fc_parts.join(";")]);
            args.extend(["-map".into(), "[vout]".into()]);
            args.extend(maps);
            args.extend(enc_args.iter().cloned());
            if light {
                args.extend(["-threads".into(), "2".into()]);
            }
            list.push(PipelineSpec {
                label: if light { "x264 light".to_string() } else { (*enc_label).to_string() },
                sys: sys.map(str::to_string),
                has_audio,
                has_mic,
                args,
            });
        }
    };

    if sys_audio.is_some() && mic_audio.is_some() {
        append_audio_mode(&mut out, sys_audio, mic_audio);
    }
    if sys_audio.is_some() {
        append_audio_mode(&mut out, sys_audio, None);
    } else if mic_audio.is_some() {
        append_audio_mode(&mut out, None, mic_audio);
    }
    // The chosen device gives nothing: Windows' own sound instead of no sound.
    #[cfg(target_os = "windows")]
    if sys_audio.is_some_and(|d| d != SYSTEM_SOUND) {
        if mic_audio.is_some() {
            append_audio_mode(&mut out, Some(SYSTEM_SOUND), mic_audio);
        }
        append_audio_mode(&mut out, Some(SYSTEM_SOUND), None);
    }
    // Always include video-only fallback so recording never fails due to audio driver errors
    append_audio_mode(&mut out, None, None);

    out
}

/// "Install & repair": installs ffmpeg if missing, forgets cached ffmpeg probes
/// and the last working pipeline, then restarts the replay buffer from scratch.
pub fn repair_capture(app: &AppHandle) -> Result<ReplayStatus, String> {
    if crate::platform::install_ffmpeg()? {
        return Err(crate::tr!(
            "FFmpeg installé : redémarre Kuro pour l'utiliser",
            "FFmpeg installed: restart Kuro to use it"
        ));
    }
    *FFMPEG_PROBE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *INPUT_QUEUE_SUPPORTED.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *LAST_GOOD_PIPELINE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    stop_replay_buffer(app);
    start_replay_buffer(app)
}

struct PipelineFailure {
    message: String,
    /// It ran but recorded nothing (as opposed to refusing to start).
    stalled: bool,
}

/// Which pipelines to try again after `fallback` worked: the first ones with
/// sound, then the first without, and the fallback itself last.
fn second_chances<'a>(stalled: &[&'a PipelineSpec], fallback: &'a PipelineSpec) -> Vec<&'a PipelineSpec> {
    let mut again: Vec<&PipelineSpec> = Vec::new();
    // Each try can take 4 s: only a few.
    again.extend(stalled.iter().take(2));
    // The same capture as the fallback, with the sound it lacks.
    if let Some(same) = stalled.iter().rev().find(|s| s.label == fallback.label && s.has_audio && !fallback.has_audio) {
        if !again.iter().any(|s| std::ptr::eq(*s, *same)) {
            again.push(same);
        }
    }
    again.push(fallback);
    again
}

/// Starts ffmpeg with this pipeline; Ok once it really records.
fn try_pipeline(spec: &PipelineSpec, gop: &str, wrap_count: &str, buf_dir: &Path) -> Result<Child, PipelineFailure> {
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y", "-hide_banner", "-loglevel", "error"]);
    cmd.args(&spec.args);
    cmd.args([
        "-g",
        gop,
        "-f",
        "segment",
        "-segment_time",
        &SEGMENT_SECS.to_string(),
        "-segment_wrap",
        wrap_count,
        "-segment_format",
        "mpegts",
        "-reset_timestamps",
        "1",
    ]);
    cmd.arg(buf_dir.join("seg_%03d.ts"));
    let piped_sound = spec.args.iter().any(|a| a == "pipe:0");
    cmd.stdin(if piped_sound { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::null()).stderr(Stdio::piped());
    crate::platform::below_normal_priority(&mut cmd);

    let mut child = cmd.spawn().map_err(|e| PipelineFailure { message: e.to_string(), stalled: false })?;
    crate::platform::tie_to_app_lifetime(&child);
    #[cfg(target_os = "windows")]
    if let Some(stdin) = child.stdin.take() {
        crate::system_sound::feed(stdin);
    }

    let stderr_tail = Arc::new(Mutex::new(String::new()));
    if let Some(stderr) = child.stderr.take() {
        let tail_clone = Arc::clone(&stderr_tail);
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                *tail_clone.lock().unwrap_or_else(|e| e.into_inner()) = line;
            }
        });
    }

    let mut exited_early = false;
    for _ in 0..18 {
        std::thread::sleep(Duration::from_millis(200));
        if !matches!(child.try_wait(), Ok(None)) {
            exited_early = true;
            break;
        }
        let recorded = fs::read_dir(buf_dir).is_ok_and(|rd| {
            rd.flatten().any(|e| {
                e.path().extension().and_then(|x| x.to_str()) == Some("ts")
                    && fs::metadata(e.path()).is_ok_and(|m| m.len() > 4096)
            })
        });
        if recorded {
            return Ok(child);
        }
    }

    if !exited_early {
        let _ = child.kill();
    }
    let _ = child.wait();
    let tail = stderr_tail.lock().unwrap_or_else(|e| e.into_inner()).trim().to_string();
    let message = if tail.is_empty() && !exited_early {
        crate::tr!("{}: aucune trame capturée", "{}: no frame captured", spec.label)
    } else {
        tail
    };
    log_skipped_pipeline(buf_dir, spec, &message);
    clear_buffer_ts(buf_dir);
    Err(PipelineFailure { message, stalled: !exited_early })
}

/// Why each pipeline was skipped, so a fallback to a heavier one can be explained.
fn log_skipped_pipeline(buf_dir: &Path, spec: &PipelineSpec, message: &str) {
    use std::io::Write;
    let path = buf_dir.join("replay.log");
    // Only the recent past matters: start over past 256 KB.
    let full = fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024);
    let file = fs::OpenOptions::new().create(true).write(true).append(!full).truncate(full).open(&path);
    if let Ok(mut log) = file {
        let _ = writeln!(log, "{} {} ({}): {message}", now_unix(), spec.label, if spec.has_audio { "audio" } else { "video" });
    }
}

pub fn start_replay_buffer(app: &AppHandle) -> Result<ReplayStatus, String> {
    if !load_settings(app).capture.clips_enabled {
        return Err(clips_off_error());
    }
    if !is_ffmpeg_available() {
        let mut g = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
        g.last_error = Some(crate::tr!("FFmpeg introuvable dans le PATH système", "FFmpeg was not found in the system PATH"));
        return Err(crate::tr!("FFmpeg introuvable dans le PATH système", "FFmpeg was not found in the system PATH"));
    }
    if !crate::platform::can_record() {
        let why = if cfg!(target_os = "macos") {
            crate::tr!("Les clips ne sont pas encore disponibles sur Mac", "Clips aren't available on Mac yet")
        } else {
            crate::tr!("Les clips demandent une session X11 : sous Wayland, l'image est noire", "Clips need an X11 session: on Wayland, the picture is black")
        };
        state_mutex().lock().unwrap_or_else(|e| e.into_inner()).last_error = Some(why.clone());
        return Err(why);
    }

    let _starting = START_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let current = get_replay_status(app);
    if current.active {
        return Ok(current);
    }

    let cap_cfg = load_settings(app).capture;
    let fps = match cap_cfg.fps {
        30 => 30,
        120 => 120,
        _ => 60,
    };
    let gop_str = fps.to_string();
    let draw_mouse = if cap_cfg.include_cursor { "1" } else { "0" };
    let cq = quality_cq(&cap_cfg.quality);

    // The buffer keeps at least BUFFER_MIN_SECS: a kill streak (an ACE) can
    // last longer than the clip length the user picked.
    let segments = (buffer_secs(cap_cfg.replay_duration) / SEGMENT_SECS).max(4);
    let wrap_count = (segments + 3).to_string();

    let target = match cap_cfg.resolution.as_str() {
        "1440p" => Some((1440, "scale=-2:1440")),
        "1080p" => Some((1080, "scale=-2:1080")),
        "720p" => Some((720, "scale=-2:720")),
        _ => None,
    };
    let scale_opt = target
    // Scaling forces the CPU round-trip; skip it when the screen is no taller
    // than the target so capture stays zero-copy.
    .filter(|(h, _)| primary_screen_height().is_none_or(|screen| screen > *h))
    .map(|(_, filter)| filter);

    let buf_dir = buffer_dir(app)?;
    clear_buffer_ts(&buf_dir);

    // Listing them runs ffmpeg: only when a device was picked.
    let picked = |device: &str| !matches!(device.trim().to_ascii_lowercase().as_str(), "" | "none" | "auto");
    let available_devs = if cfg!(not(target_os = "windows")) || picked(&cap_cfg.audio_device) || picked(&cap_cfg.mic_device) {
        list_audio_devices()
    } else {
        Vec::new()
    };
    let sys_audio = resolve_system_audio_device(&cap_cfg.audio_device, &available_devs);
    let mic_audio = resolve_mic_device(&cap_cfg.mic_device, &available_devs, sys_audio.as_deref());

    #[cfg(target_os = "windows")]
    crate::system_sound::set_game_only(cap_cfg.game_sound_only);
    #[cfg(target_os = "windows")]
    let window = crate::focus_log::game_window()
        .filter(|(hwnd, _, _)| *hwnd != WINDOW_REFUSED.load(Ordering::Relaxed))
        .map(|(hwnd, w, h)| GameWindow { hwnd, size: (w, h), height: target.map(|(height, _)| height) });
    #[cfg(not(target_os = "windows"))]
    let window: Option<GameWindow> = None;
    let pipelines = build_video_pipelines(
        fps,
        &cap_cfg.codec,
        draw_mouse,
        cq,
        scale_opt,
        sys_audio.as_deref(),
        mic_audio.as_deref(),
        cap_cfg.mic_noise_suppression,
        cap_cfg.separate_audio,
        window,
    );

    let mut pipelines = pipelines;
    if let Some(good) = LAST_GOOD_PIPELINE.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        // Stable: keeps that pipeline's audio variants in their usual order.
        // The game's window still comes first, when there is one.
        pipelines.sort_by_key(|p| p.label != good && !p.label.starts_with(WINDOW_LABEL));
    }

    let audio_wanted = sys_audio.is_some() || mic_audio.is_some();
    let mut last_stderr_msg = String::new();
    let mut recording: Option<(Child, &PipelineSpec)> = None;
    // Better ones that recorded nothing. Often not their fault: a game changing
    // the display mode stops every capture for a few seconds.
    let mut stalled: Vec<&PipelineSpec> = Vec::new();

    for spec in &pipelines {
        match try_pipeline(spec, &gop_str, &wrap_count, &buf_dir) {
            Ok(child) => {
                recording = Some((child, spec));
                break;
            }
            Err(failure) => {
                if failure.stalled {
                    stalled.push(spec);
                }
                last_stderr_msg = failure.message;
            }
        }
    }

    // The screen answers again: give the best ones a second chance, or the
    // whole session would stay on a fallback (no sound, or a heavier encoding).
    if let Some((mut child, fallback)) = recording.take_if(|_| !stalled.is_empty()) {
        let _ = child.kill();
        let _ = child.wait();
        clear_buffer_ts(&buf_dir);
        recording = second_chances(&stalled, fallback)
            .into_iter()
            .find_map(|spec| try_pipeline(spec, &gop_str, &wrap_count, &buf_dir).ok().map(|child| (child, spec)));
    }

    if let Some((child, spec)) = recording {
        let mut guard = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
        guard.child = Some(child);
        guard.encoder = spec.label.clone();
        guard.audio_active = spec.has_audio;
        guard.mic_active = spec.has_mic;
        guard.audio_wanted = audio_wanted;
        guard.audio_device = spec.sys.clone().or_else(|| mic_audio.clone().filter(|_| spec.has_mic)).unwrap_or_default();
        guard.buffer_dir = Some(buf_dir);
        guard.last_error = None;
        guard.last_event = Some(crate::tr!(
            "Buffer actif ({}{}{})", "Buffer active ({}{}{})",
            spec.label,
            if spec.has_audio { " + Audio" } else { "" },
            if spec.has_mic { " + Micro" } else { "" }
        ));
        drop(guard);
        #[cfg(target_os = "windows")]
        if let Some(w) = window.filter(|_| spec.label.starts_with(WINDOW_LABEL)) {
            WINDOW_RECORDED.store(w.hwnd, Ordering::Relaxed);
        }
        if !spec.label.starts_with(WINDOW_LABEL) {
            #[cfg(target_os = "windows")]
            if let Some(w) = window {
                WINDOW_REFUSED.store(w.hwnd, Ordering::Relaxed);
            }
            *LAST_GOOD_PIPELINE.lock().unwrap_or_else(|e| e.into_inner()) = Some(spec.label.clone());
        }
        return Ok(get_replay_status(app));
    }

    let final_err = if last_stderr_msg.is_empty() {
        crate::tr!("Impossible de démarrer le buffer Replay (aucun encodeur compatible)", "Couldn't start the replay buffer (no compatible encoder)")
    } else {
        crate::tr!("Échec buffer Replay : {last_stderr_msg}", "Replay buffer failed: {last_stderr_msg}")
    };

    let mut guard = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
    guard.last_error = Some(final_err.clone());
    Err(final_err)
}

/// Automatically deletes oldest UNPINNED captures when folder size exceeds max_storage_gb.
pub fn enforce_storage_limit(app: &AppHandle) {
    let max_gb = load_settings(app).capture.max_storage_gb;
    if max_gb == 0 {
        return;
    }
    let limit_bytes = (max_gb as u64) * 1024 * 1024 * 1024;
    let Ok(dir) = captures_dir(app) else {
        return;
    };
    let meta_map = load_meta_map(&dir);
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };

    let mut files: Vec<(SystemTime, u64, bool, String, PathBuf)> = Vec::new();
    let mut total_bytes: u64 = 0;

    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !matches!(ext.as_str(), "mp4" | "mkv" | "png" | "jpg" | "jpeg" | "webp") {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let sz = meta.len();
        total_bytes = total_bytes.saturating_add(sz);
        let modified = meta.modified().unwrap_or(UNIX_EPOCH);
        let fname = entry.file_name().to_string_lossy().to_string();
        let pinned = meta_map.get(&fname).map(|m| m.pinned).unwrap_or(false);
        files.push((modified, sz, pinned, fname, p));
    }

    if total_bytes <= limit_bytes {
        return;
    }

    files.sort_by_key(|(t, _, _, _, _)| *t);
    for (_, sz, pinned, fname, path) in files {
        if total_bytes <= limit_bytes {
            break;
        }
        if pinned {
            continue;
        }
        if fs::remove_file(&path).is_ok() {
            total_bytes = total_bytes.saturating_sub(sz);
            remove_meta_entry(&dir, &fname);
        }
    }
}

/// A recorded piece of the replay and the time it covers.
#[derive(Debug, Clone, PartialEq)]
struct Segment {
    start: SystemTime,
    end: SystemTime,
    path: PathBuf,
    /// Still being written: read up to `end`, just before its unfinished tail.
    open: bool,
}

impl Segment {
    fn secs(&self) -> f64 {
        self.end.duration_since(self.start).unwrap_or_default().as_secs_f64()
    }
}

/// When each replay piece was recorded, from the time each file was last
/// written. A piece starts when the one before it was closed: pieces are cut
/// at the first key frame after SEGMENT_SECS, so they can be longer, and
/// counting them all as SEGMENT_SECS would put every bookmark off.
fn segment_timeline(mut files: Vec<(SystemTime, PathBuf)>, now: SystemTime) -> Vec<Segment> {
    let nominal = Duration::from_secs(SEGMENT_SECS as u64);
    let tail = Duration::from_millis(300);
    files.sort_by_key(|(t, _)| *t);
    let count = files.len();
    let mut out: Vec<Segment> = Vec::with_capacity(count);
    for (i, (written, path)) in files.into_iter().enumerate() {
        let before = out.last().map(|s| s.end);
        // The newest file is still open when it was written just now, or (on
        // Windows, where that time only moves when a file is opened or closed)
        // when it is too short to have been closed.
        let too_short = before.is_some_and(|b| written.duration_since(b).unwrap_or_default() + tail < nominal);
        let open = i + 1 == count
            && before.is_some()
            && (too_short || now.duration_since(written).unwrap_or_default() < Duration::from_millis(700));
        let end = if open { now.checked_sub(tail).unwrap_or(now) } else { written };
        let start = match before {
            Some(b) if end.duration_since(b).unwrap_or_default() <= nominal * 3 => b,
            _ => end.checked_sub(nominal).unwrap_or(UNIX_EPOCH),
        };
        if open && end.duration_since(start).unwrap_or_default() < Duration::from_millis(500) {
            continue;
        }
        out.push(Segment { start, end, path, open });
    }
    out
}

/// The replay pieces on disk, oldest first.
fn replay_segments(dir: &Path, now: SystemTime) -> std::io::Result<Vec<Segment>> {
    let files = fs::read_dir(dir)?
        .flatten()
        .filter_map(|entry| {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) != Some("ts") {
                return None;
            }
            // Not entry.metadata(): Windows keeps the size of an open file out of the folder's listing.
            let meta = fs::metadata(&p).ok()?;
            (meta.len() >= 2048).then(|| (meta.modified().unwrap_or(UNIX_EPOCH), p))
        })
        .collect();
    Ok(segment_timeline(files, now))
}

/// Where a moment is in a clip made of these pieces, in seconds. None when the
/// clip doesn't show it (before, after, or in a part left out).
fn position_in_clip(segments: &[Segment], at: SystemTime) -> Option<f64> {
    let mut base = 0.0;
    for (i, s) in segments.iter().enumerate() {
        // A moment right after the last frame still belongs to the clip.
        let slack = Duration::from_secs(u64::from(i + 1 == segments.len()));
        if at <= s.end + slack {
            return at.duration_since(s.start).ok().map(|d| base + d.as_secs_f64().min(s.secs()));
        }
        base += s.secs();
    }
    None
}

/// The list ffmpeg joins into a clip.
fn concat_list(segments: &[Segment]) -> String {
    let mut body = String::new();
    for s in segments {
        let escaped = s.path.to_string_lossy().replace('\\', "/").replace('\'', "'\\''");
        body.push_str(&format!("file '{escaped}'\n"));
        if s.open {
            // outpoint is in the segment's own clock, which starts at its start_time
            // (~1.4s for MPEG-TS), not at 0.
            body.push_str(&format!("outpoint {:.3}\n", probe_start_secs(&s.path) + s.secs()));
        }
    }
    body
}

/// A clip saved lately and the pieces it was made of: an event read after the
/// clip was saved (slow text recognition) still gets its bookmark.
struct RecentClip {
    dir: PathBuf,
    filename: String,
    segments: Vec<Segment>,
    /// Its only event bookmark is the stand-in placed near the end.
    stand_in: bool,
}

static RECENT_CLIPS: Mutex<Vec<RecentClip>> = Mutex::new(Vec::new());
/// A VALORANT match is checked against Riot's record once it is over.
const RECENT_CLIPS_KEPT: usize = 60;

/// The marker at `at` belongs between `markers` unless the same event is there already.
fn insert_marker(markers: &mut Vec<ClipMarker>, time_sec: f64, label: &str, kind: &str) -> bool {
    if markers.iter().any(|m| m.kind == kind && m.label == label && (m.time_sec - time_sec).abs() < 0.7) {
        return false;
    }
    markers.push(ClipMarker { time_sec, label: label.to_string(), kind: kind.to_string() });
    markers.sort_by(|a, b| a.time_sec.total_cmp(&b.time_sec));
    true
}

#[derive(Clone, Serialize)]
struct MarkersPayload {
    id: String,
    markers: Vec<ClipMarker>,
}

/// Adds an event to the clips already saved that show it.
fn mark_saved_clips(app: &AppHandle, label: &str, at: SystemTime) {
    let mut recent = RECENT_CLIPS.lock().unwrap_or_else(|e| e.into_inner());
    for clip in recent.iter_mut() {
        let Some(time_sec) = position_in_clip(&clip.segments, at) else { continue };
        let mut changed = None;
        update_meta(&clip.dir, |map| {
            if let Some(entry) = map.get_mut(&clip.filename) {
                if clip.stand_in {
                    entry.markers.retain(|m| m.kind != "autoclip");
                }
                if insert_marker(&mut entry.markers, time_sec, label, "autoclip") || clip.stand_in {
                    changed = Some(entry.markers.clone());
                }
            }
        });
        if let Some(markers) = changed {
            clip.stand_in = false;
            let _ = app.emit("capture-markers", MarkersPayload { id: clip.filename.clone(), markers });
        }
    }
}

/// Replaces the event bookmarks of a saved clip with the exact moments.
pub fn set_event_markers(app: &AppHandle, path: &str, label: &str, at: &[SystemTime]) {
    let mut recent = RECENT_CLIPS.lock().unwrap_or_else(|e| e.into_inner());
    let name = Path::new(path).file_name().map(|n| n.to_string_lossy().to_string());
    let Some(clip) = recent.iter_mut().find(|c| Some(&c.filename) == name.as_ref()) else { return };
    let times: Vec<f64> = at.iter().filter_map(|t| position_in_clip(&clip.segments, *t)).collect();
    if times.is_empty() {
        return;
    }
    let mut changed = None;
    update_meta(&clip.dir, |map| {
        if let Some(entry) = map.get_mut(&clip.filename) {
            entry.markers.retain(|m| m.kind != "autoclip");
            for t in &times {
                insert_marker(&mut entry.markers, *t, label, "autoclip");
            }
            entry.footage_start = clip.segments.first().map(|s| unix_secs(s.start));
            changed = Some(entry.markers.clone());
        }
    });
    if let Some(markers) = changed {
        clip.stand_in = false;
        let _ = app.emit("capture-markers", MarkersPayload { id: clip.filename.clone(), markers });
    }
}

/// `until`: the clip ends there (an auto-clip ends shortly after its event,
/// not when it is saved); None ends it now.
pub fn save_replay_clip_with_meta(
    app: &AppHandle,
    game_name: Option<String>,
    auto_captured: bool,
    trigger_label: Option<String>,
    from: Option<SystemTime>,
    until: Option<SystemTime>,
) -> Result<CaptureItem, String> {
    if !load_settings(app).capture.clips_enabled {
        return Err(clips_off_error());
    }
    let status = get_replay_status(app);
    if !status.active {
        return Err(crate::tr!("Rien à clipper : Kuro enregistre pendant tes jeux", "Nothing to clip: Kuro records while you play"));
    }

    let _lock = export_lock().lock().unwrap_or_else(|e| e.into_inner());
    let cap_cfg = load_settings(app).capture;
    let mut keep_segments = ((cap_cfg.replay_duration / SEGMENT_SECS).max(4)) as usize;

    let buf_dir = buffer_dir(app)?;
    let out_dir = captures_dir(app)?;

    // The piece ffmpeg is still writing holds the last seconds before the
    // hotkey, the moment the user wants: MPEG-TS is readable mid-write.
    let mut segments = replay_segments(&buf_dir, SystemTime::now())
        .map_err(|e| crate::tr!("Lecture buffer impossible: {e}", "Can't read the buffer: {e}"))?;
    if let Some(end) = until {
        // Up to the piece holding `end`.
        if segments.iter().any(|s| s.start <= end) {
            segments.retain(|s| s.start <= end);
        }
    }

    // A clip of an action that started earlier (a kill streak): from its start,
    // even past the usual clip length.
    if let Some(start) = from {
        keep_segments = keep_segments.max(segments.iter().filter(|s| !s.open && s.end > start).count());
    }

    if segments.is_empty() {
        return Err(crate::tr!("Buffer en cours d'initialisation, patientez 2 secondes", "The buffer is starting, wait 2 seconds"));
    }

    let take = keep_segments + usize::from(segments.last().is_some_and(|s| s.open));
    // "Clip the game only": what was recorded while the player was in another
    // window is left out, and the clip reaches further back to keep its length.
    let game_only = if cap_cfg.clip_game_only {
        let ends: Vec<(SystemTime, PathBuf)> = segments.iter().map(|s| (s.end, s.path.clone())).collect();
        crate::focus_log::game_only_segments(&ends, take, Duration::from_secs(SEGMENT_SECS as u64))
    } else {
        None
    };
    let chosen: Vec<Segment> = match game_only {
        Some(kept) => segments.into_iter().filter(|s| kept.iter().any(|(_, p)| *p == s.path)).collect(),
        None => segments.split_off(segments.len().saturating_sub(take)),
    };
    let clip_span_secs: f64 = chosen.iter().map(Segment::secs).sum();

    let ts = now_unix();
    let seq = FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let concat_path = buf_dir.join(format!("concat_{ts}_{seq}.txt"));
    fs::write(&concat_path, concat_list(&chosen))
        .map_err(|e| crate::tr!("Erreur création liste concat: {e}", "Couldn't create the concat list: {e}"))?;

    let prefix = if auto_captured { "autoclip" } else { "clip" };
    let filename = format!("{prefix}_{ts}_{seq}.mp4");
    let out_path = out_dir.join(&filename);

    let result = Command::new("ffmpeg")
        .args([
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-fflags",
            "+genpts",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
        ])
        .arg(&concat_path)
        .args(EVERY_TRACK)
        .args(["-c", "copy", "-movflags", "+faststart"])
        .arg(&out_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .no_window()
        .status();

    let _ = fs::remove_file(&concat_path);

    match result {
        Ok(s) if s.success() && out_path.exists() => {
            let resolved_game = game_name.or_else(|| detect_active_game_name(app));
            crate::telemetry::clip(app, auto_captured, resolved_game.as_deref());

            // The bookmarks placed during this clip.
            let mut markers: Vec<ClipMarker> = Vec::new();
            for bm in &state_mutex().lock().unwrap_or_else(|e| e.into_inner()).bookmarks {
                if let Some(time_sec) = position_in_clip(&chosen, bm.recorded_at) {
                    insert_marker(&mut markers, time_sec, &bm.label, &bm.kind);
                }
            }

            // One marker per kill already placed (add_event_marker): no extra one at the end.
            let stand_in = auto_captured && !markers.iter().any(|m| m.kind == "autoclip");
            if stand_in {
                let lbl = trigger_label.clone().unwrap_or_else(|| "Action".to_string());
                markers.push(ClipMarker {
                    time_sec: (clip_span_secs - 2.5).max(1.0),
                    label: lbl,
                    kind: "autoclip".to_string(),
                });
            }

            let footage_start = chosen.first().filter(|_| auto_captured && !stand_in).map(|s| unix_secs(s.start));
            save_meta_entry(
                &out_dir,
                &filename,
                CaptureMetaEntry {
                    footage_start,
                    game_name: resolved_game.clone(),
                    auto_captured,
                    trigger_label: trigger_label.clone(),
                    pinned: false,
                    custom_title: None,
                    markers: markers.clone(),
                },
            );
            {
                let mut recent = RECENT_CLIPS.lock().unwrap_or_else(|e| e.into_inner());
                recent.push(RecentClip { dir: out_dir.clone(), filename: filename.clone(), segments: chosen, stand_in });
                let extra = recent.len().saturating_sub(RECENT_CLIPS_KEPT);
                recent.drain(..extra);
            }
            enforce_storage_limit(app);

            let evt = trigger_label
                .as_ref()
                .map(|l| format!("{l} · {}", resolved_game.as_deref().unwrap_or("Clip")))
                .unwrap_or_else(|| {
                    crate::tr!(
                        "Clip sauvegardé · {}", "Clip saved · {}",
                        resolved_game.as_deref().unwrap_or("Manuel")
                    )
                });
            record_engine_event(evt);
            MATCH_CLIPS.fetch_add(1, Ordering::Relaxed);
            if auto_captured {
                MATCH_AUTO_CLIPS.fetch_add(1, Ordering::Relaxed);
            }

            let size_bytes = fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
            Ok(CaptureItem {
                footage_start,
                id: filename.clone(),
                filename,
                path: out_path.to_string_lossy().to_string(),
                kind: "clip".to_string(),
                created_at: ts,
                size_bytes,
                game_name: resolved_game,
                auto_captured,
                trigger_label,
                pinned: false,
                custom_title: None,
                markers,
            })
        }
        _ => {
            let mut g = state_mutex().lock().unwrap_or_else(|e| e.into_inner());
            g.last_error = Some(crate::tr!("Échec de l'exportation concat du clip", "Clip export (concat) failed"));
            Err(crate::tr!("Échec de l'exportation du clip", "Clip export failed"))
        }
    }
}

fn clips_off_error() -> String {
    crate::tr!("Les clips sont désactivés", "Clipping is turned off")
}

/// Turns every clip feature on or off at once (settings view and tray).
pub fn set_clips_enabled(app: &AppHandle, enabled: bool) -> Result<crate::models::AppSettings, String> {
    let settings = {
        let _edit = crate::storage::lock_settings();
        let mut settings = load_settings(app);
        settings.capture.clips_enabled = enabled;
        crate::storage::save_settings_to_disk(app, &settings)?;
        settings
    };
    apply_clips_enabled(app, &settings.capture);
    let _ = app.emit("capture-settings-changed", settings.clone());
    Ok(settings)
}

/// Starts or stops the replay buffer and hotkeys to match `clips_enabled`.
pub fn apply_clips_enabled(app: &AppHandle, settings: &CaptureSettings) {
    let _ = sync_global_shortcuts(app, settings);
    if settings.clips_enabled && !settings.record_without_game {
        // The watcher starts it with the game.
        let _ = app.emit("replay-status-changed", get_replay_status(app));
    } else if settings.clips_enabled {
        let bg = app.clone();
        std::thread::spawn(move || {
            let _ = start_replay_buffer(&bg);
            let _ = bg.emit("replay-status-changed", get_replay_status(&bg));
        });
    } else {
        set_manual_recording(false);
        let status = stop_replay_buffer(app);
        let _ = app.emit("replay-status-changed", status);
    }
    crate::tray::refresh(app);
}

/// Records about 5 seconds, with a chime playing, then checks the picture and
/// the sound of what was recorded. Nothing is kept.
pub fn test_capture(app: &AppHandle) -> Result<crate::models::CaptureTest, String> {
    struct Testing;
    impl Drop for Testing {
        fn drop(&mut self) {
            TESTING.store(false, Ordering::SeqCst);
        }
    }
    if TESTING.swap(true, Ordering::SeqCst) {
        return Err(crate::tr!("Un test est déjà en cours", "A test is already running"));
    }
    let _testing = Testing;

    let was_active = get_replay_status(app).active;
    let status = start_replay_buffer(app)?;
    let started = SystemTime::now();
    std::thread::sleep(Duration::from_millis(1500));
    overlay::play_chime("clip");
    std::thread::sleep(Duration::from_millis(1500));
    overlay::play_chime("clip");
    std::thread::sleep(Duration::from_millis(2500));

    let result = check_recording(app, started);
    if !was_active {
        stop_replay_buffer(app);
    }
    let _ = app.emit("replay-status-changed", get_replay_status(app));
    let (black, loudest) = result?;
    #[cfg(target_os = "windows")]
    let game_sound = crate::system_sound::records_game_only();
    #[cfg(not(target_os = "windows"))]
    let game_sound = false;

    let capture = load_settings(app).capture;
    let off = |device: &str| matches!(device.trim().to_ascii_lowercase().as_str(), "" | "none");
    Ok(crate::models::CaptureTest {
        encoder: status.encoder,
        game_sound,
        video: if black { "black" } else { "ok" }.to_string(),
        sound: if off(&capture.audio_device) {
            "off"
        } else if !status.audio_active || loudest.is_none() {
            "missing"
        } else if loudest.is_some_and(|db| db < -60.0) {
            "silent"
        } else {
            "ok"
        }
        .to_string(),
        mic: if off(&capture.mic_device) {
            "off"
        } else if status.mic_active {
            "ok"
        } else {
            "missing"
        }
        .to_string(),
    })
}

/// Is the picture black, and how loud is the loudest sound (dB, None without a
/// sound track), in what was recorded since `since`?
fn check_recording(app: &AppHandle, since: SystemTime) -> Result<(bool, Option<f64>), String> {
    let dir = buffer_dir(app)?;
    let nothing = || crate::tr!("Aucune image enregistrée", "Nothing was recorded");
    let segments: Vec<Segment> = replay_segments(&dir, SystemTime::now())
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|s| s.end > since)
        .collect();
    if segments.is_empty() {
        return Err(nothing());
    }
    let list = dir.join("test.txt");
    fs::write(&list, concat_list(&segments)).map_err(|e| e.to_string())?;
    let run = |filters: &[&str]| {
        Command::new("ffmpeg")
            .args(["-hide_banner", "-nostdin", "-f", "concat", "-safe", "0", "-i"])
            .arg(&list)
            .args(filters)
            .args(["-f", "null", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .no_window()
            .output()
            .map(|o| String::from_utf8_lossy(&o.stderr).to_string())
            .map_err(|e| e.to_string())
    };
    let video = run(&["-an", "-vf", "fps=2,scale=320:-2,blackframe=amount=98:threshold=20"]);
    let audio = run(&["-vn", "-af", "volumedetect"]);
    let _ = fs::remove_file(&list);
    let (frames, black) = count_black_frames(&video?);
    if frames == 0 {
        return Err(nothing());
    }
    Ok((black >= frames, loudest_db(&audio?)))
}

/// Frames read, and how many were black, from ffmpeg's report.
fn count_black_frames(report: &str) -> (usize, usize) {
    let black = report.matches("pblack:").count();
    let frames = report
        .rsplit("frame=")
        .next()
        .filter(|_| report.contains("frame="))
        .and_then(|rest| rest.split_whitespace().next()?.parse().ok())
        .unwrap_or(0);
    (frames, black)
}

/// volumedetect's max_volume.
fn loudest_db(report: &str) -> Option<f64> {
    report.split("max_volume:").nth(1)?.split_whitespace().next()?.parse().ok()
}

pub fn save_replay_clip(app: &AppHandle) -> Result<CaptureItem, String> {
    save_replay_clip_with_meta(app, None, false, None, None, None)
}

/// Seconds of footage the replay buffer holds.
pub const BUFFER_MIN_SECS: u32 = 90;

/// Longer buffer asked by a game integration (Fortnite: the whole match,
/// clipped from its replay file once it ends). 0 = none.
static BUFFER_OVERRIDE_SECS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn set_buffer_override(secs: u32) {
    BUFFER_OVERRIDE_SECS.store(secs, std::sync::atomic::Ordering::SeqCst);
}

pub fn buffer_secs(replay_duration: u32) -> u32 {
    replay_duration
        .max(BUFFER_MIN_SECS)
        .max(BUFFER_OVERRIDE_SECS.load(std::sync::atomic::Ordering::SeqCst))
}

pub fn trim_clip(
    app: &AppHandle,
    path: String,
    start_sec: f64,
    end_sec: f64,
) -> Result<CaptureItem, String> {
    if !is_ffmpeg_available() {
        return Err(crate::tr!("FFmpeg introuvable dans le PATH système", "FFmpeg was not found in the system PATH"));
    }
    if end_sec <= start_sec || (end_sec - start_sec) < 0.4 {
        return Err(crate::tr!("La durée de découpe doit être d'au moins 0,4 s", "The trimmed clip must be at least 0.4 s long"));
    }

    let base = captures_dir(app)?;
    let src = PathBuf::from(&path);
    let canon_base = fs::canonicalize(&base).map_err(|e| crate::tr!("Erreur dossier: {e}", "Folder error: {e}"))?;
    let canon_src = fs::canonicalize(&src).map_err(|e| crate::tr!("Fichier introuvable: {e}", "File not found: {e}"))?;

    if !canon_src.starts_with(&canon_base) {
        return Err(crate::tr!("Chemin de clip invalide", "Invalid clip path"));
    }

    let src_name = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let prev_meta = load_meta_map(&base).get(&src_name).cloned();

    let ts = now_unix();
    let seq = FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let filename = format!("clip_trim_{ts}_{seq}.mp4");
    let out_path = base.join(&filename);
    let start_str = format!("{start_sec:.3}");
    let end_str = format!("{end_sec:.3}");

    let status = Command::new("ffmpeg")
        .args([
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            &start_str,
            "-to",
            &end_str,
            "-i",
        ])
        .arg(&canon_src)
        .args(EVERY_TRACK)
        .args(["-c", "copy", "-movflags", "+faststart"])
        .arg(&out_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .no_window()
        .status()
        .map_err(|e| crate::tr!("Erreur FFmpeg trim: {e}", "FFmpeg trim error: {e}"))?;

    if !status.success() || !out_path.exists() {
        return Err(crate::tr!("Échec de la découpe du clip", "Trimming the clip failed"));
    }

    let game_name = prev_meta.as_ref().and_then(|m| m.game_name.clone());
    let custom_title = prev_meta.as_ref().and_then(|m| m.custom_title.clone());
    let shifted_markers: Vec<ClipMarker> = prev_meta
        .as_ref()
        .map(|m| {
            m.markers
                .iter()
                .filter(|mk| mk.time_sec >= start_sec && mk.time_sec <= end_sec)
                .map(|mk| ClipMarker {
                    time_sec: (mk.time_sec - start_sec).max(0.0),
                    label: mk.label.clone(),
                    kind: mk.kind.clone(),
                })
                .collect()
        })
        .unwrap_or_default();

    save_meta_entry(
        &base,
        &filename,
        CaptureMetaEntry {
            footage_start: None,
            game_name: game_name.clone(),
            auto_captured: false,
            trigger_label: Some(crate::tr!("Découpé", "Trimmed")),
            pinned: false,
            custom_title: custom_title.clone(),
            markers: shifted_markers.clone(),
        },
    );

    let size_bytes = fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
    Ok(CaptureItem {
        footage_start: None,
        id: filename.clone(),
        filename,
        path: out_path.to_string_lossy().to_string(),
        kind: "clip".to_string(),
        created_at: ts,
        size_bytes,
        game_name,
        auto_captured: false,
        trigger_label: Some(crate::tr!("Découpé", "Trimmed")),
        pinned: false,
        custom_title,
        markers: shifted_markers,
    })
}

/// Name and path of a new video in the captures folder.
pub(crate) fn new_capture_path(app: &AppHandle, prefix: &str) -> Result<(String, PathBuf), String> {
    let filename = format!("{prefix}_{}_{}.mp4", now_unix(), FILE_SEQ.fetch_add(1, Ordering::Relaxed));
    let path = captures_dir(app)?.join(&filename);
    Ok((filename, path))
}

/// Records a video made from clips (a reel) among the captures.
pub(crate) fn register_capture(
    app: &AppHandle,
    filename: &str,
    path: &Path,
    game_name: Option<String>,
    label: &str,
    markers: Vec<ClipMarker>,
) -> Result<CaptureItem, String> {
    save_meta_entry(
        &captures_dir(app)?,
        filename,
        CaptureMetaEntry {
            footage_start: None,
            game_name: game_name.clone(),
            auto_captured: false,
            trigger_label: Some(label.to_string()),
            pinned: false,
            custom_title: None,
            markers: markers.clone(),
        },
    );
    Ok(CaptureItem {
        footage_start: None,
        id: filename.to_string(),
        filename: filename.to_string(),
        path: path.to_string_lossy().to_string(),
        kind: "clip".to_string(),
        created_at: now_unix(),
        size_bytes: fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        game_name,
        auto_captured: false,
        trigger_label: Some(label.to_string()),
        pinned: false,
        custom_title: None,
        markers,
    })
}

/// Timestamp of a file's first packet (MPEG-TS segments start around 1.4s, not 0).
fn probe_start_secs(path: &Path) -> f64 {
    Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=start_time", "-of", "csv=p=0"])
        .arg(path)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .no_window()
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<f64>().ok())
        .filter(|s| s.is_finite() && *s >= 0.0)
        .unwrap_or(1.4)
}

pub(crate) fn probe_duration_secs(path: &Path) -> f64 {
    let Ok(output) = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
        ])
        .arg(path)
        .no_window()
        .output()
    else {
        return 30.0;
    };

    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|d| *d > 1.0 && d.is_finite())
        .unwrap_or(30.0)
}

/// Extracts 120 normalized RMS audio amplitude bars (0.08..=1.0) via FFmpeg for the Segra Studio waveform.
pub fn get_clip_waveform(app: &AppHandle, path: String) -> Result<Vec<f32>, String> {
    const BARS: usize = 120;
    let base = captures_dir(app)?;
    let src = PathBuf::from(&path);
    let canon_base = fs::canonicalize(&base).map_err(|e| crate::tr!("Erreur dossier: {e}", "Folder error: {e}"))?;
    let canon_src = fs::canonicalize(&src).map_err(|e| crate::tr!("Fichier introuvable: {e}", "File not found: {e}"))?;
    if !canon_src.starts_with(&canon_base) {
        return Err(crate::tr!("Chemin de clip invalide", "Invalid clip path"));
    }

    let Ok(output) = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(&canon_src)
        .args(["-vn", "-ac", "1", "-ar", "200", "-f", "s16le", "-"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .no_window()
        .output()
    else {
        return Ok(vec![0.12; BARS]);
    };

    let bytes = output.stdout;
    if !output.status.success() || bytes.len() < 4 {
        return Ok(vec![0.12; BARS]);
    }

    let sample_count = bytes.len() / 2;
    let mut samples = Vec::with_capacity(sample_count);
    for chunk in bytes.chunks_exact(2) {
        samples.push(i16::from_le_bytes([chunk[0], chunk[1]]) as f32 / 32768.0);
    }

    let bucket_size = (samples.len() / BARS).max(1);
    let mut peaks = Vec::with_capacity(BARS);
    for i in 0..BARS {
        let start = i * bucket_size;
        if start >= samples.len() {
            peaks.push(0.08);
            continue;
        }
        let end = ((i + 1) * bucket_size).min(samples.len());
        let sum_sq: f32 = samples[start..end].iter().map(|s| s * s).sum();
        let rms = (sum_sq / ((end - start).max(1) as f32)).sqrt();
        peaks.push(rms);
    }

    let max_peak = peaks.iter().copied().fold(0.001_f32, f32::max);
    Ok(peaks
        .into_iter()
        .map(|p| (0.1 + 0.9 * (p / max_peak)).clamp(0.08, 1.0))
        .collect())
}

/// Captures a high-res PNG frame directly from an exact timestamp inside any video clip.
pub fn capture_clip_frame(
    app: &AppHandle,
    path: String,
    time_sec: f64,
) -> Result<CaptureItem, String> {
    if !is_ffmpeg_available() {
        return Err(crate::tr!("FFmpeg introuvable dans le PATH système", "FFmpeg was not found in the system PATH"));
    }

    let base = captures_dir(app)?;
    let src = PathBuf::from(&path);
    let canon_base = fs::canonicalize(&base).map_err(|e| crate::tr!("Erreur dossier: {e}", "Folder error: {e}"))?;
    let canon_src = fs::canonicalize(&src).map_err(|e| crate::tr!("Fichier introuvable: {e}", "File not found: {e}"))?;
    if !canon_src.starts_with(&canon_base) {
        return Err(crate::tr!("Chemin de clip invalide", "Invalid clip path"));
    }

    let src_name = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let prev_meta = load_meta_map(&base).get(&src_name).cloned();

    let ts = now_unix();
    let seq = FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let filename = format!("frame_{ts}_{seq}.png");
    let out_path = base.join(&filename);
    let t_str = format!("{:.3}", time_sec.max(0.0));

    let status = Command::new("ffmpeg")
        .args(["-y", "-hide_banner", "-loglevel", "error", "-ss", &t_str, "-i"])
        .arg(&canon_src)
        .args(["-frames:v", "1"])
        .arg(&out_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .no_window()
        .status()
        .map_err(|e| crate::tr!("Erreur extraction image: {e}", "Frame extraction error: {e}"))?;

    if !status.success() || !out_path.exists() {
        return Err(crate::tr!("Échec d'extraction de l'image", "Frame extraction failed"));
    }

    let game_name = prev_meta.as_ref().and_then(|m| m.game_name.clone());
    save_meta_entry(
        &base,
        &filename,
        CaptureMetaEntry {
            footage_start: None,
            game_name: game_name.clone(),
            auto_captured: false,
            trigger_label: Some(crate::tr!("Image du clip", "Clip frame")),
            pinned: false,
            custom_title: None,
            markers: Vec::new(),
        },
    );

    overlay::show_overlay_notification(
        app,
        "screenshot",
        crate::tr!("Image extraite du clip", "Frame extracted from the clip"),
        game_name.clone().unwrap_or_else(|| filename.clone()),
    );

    let size_bytes = fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
    Ok(CaptureItem {
        footage_start: None,
        id: filename.clone(),
        filename,
        path: out_path.to_string_lossy().to_string(),
        kind: "screenshot".to_string(),
        created_at: ts,
        size_bytes,
        game_name,
        auto_captured: false,
        trigger_label: Some(crate::tr!("Image du clip", "Clip frame")),
        pinned: false,
        custom_title: None,
        markers: Vec::new(),
    })
}

/// Re-encodes any clip to strictly fit under Discord's 10 MB free upload limit (~8.8 MB target).
pub fn compress_for_discord(app: &AppHandle, path: String) -> Result<CaptureItem, String> {
    if !is_ffmpeg_available() {
        return Err(crate::tr!("FFmpeg introuvable dans le PATH système", "FFmpeg was not found in the system PATH"));
    }

    let base = captures_dir(app)?;
    let src = PathBuf::from(&path);
    let canon_base = fs::canonicalize(&base).map_err(|e| crate::tr!("Erreur dossier: {e}", "Folder error: {e}"))?;
    let canon_src = fs::canonicalize(&src).map_err(|e| crate::tr!("Fichier introuvable: {e}", "File not found: {e}"))?;
    if !canon_src.starts_with(&canon_base) {
        return Err(crate::tr!("Chemin de clip invalide", "Invalid clip path"));
    }

    let src_name = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let prev_meta = load_meta_map(&base).get(&src_name).cloned();

    let duration = probe_duration_secs(&canon_src).max(2.0);
    let total_kbps = (8.8 * 8.0 * 1024.0) / duration;
    let video_kbps = (total_kbps - 96.0).clamp(250.0, 4500.0).round() as u32;
    let vrate = format!("{video_kbps}k");
    let maxrate = format!("{}k", (video_kbps * 12) / 10);
    let bufsize = format!("{}k", video_kbps * 2);

    let ts = now_unix();
    let seq = FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let filename = format!("discord_{ts}_{seq}.mp4");
    let out_path = base.join(&filename);

    let scale = if duration > 45.0 {
        "scale=-2:720"
    } else {
        "scale=-2:1080"
    };

    let mut encoded = false;
    for (codec, preset) in [("h264_nvenc", "p4"), ("libx264", "veryfast")] {
        let status = Command::new("ffmpeg")
            .args(["-y", "-hide_banner", "-loglevel", "error", "-i"])
            .arg(&canon_src)
            .args([
                "-vf",
                scale,
                "-c:v",
                codec,
                "-preset",
                preset,
                "-b:v",
                &vrate,
                "-maxrate",
                &maxrate,
                "-bufsize",
                &bufsize,
                "-c:a",
                "aac",
                "-b:a",
                "96k",
                "-movflags",
                "+faststart",
            ])
            .arg(&out_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .no_window()
            .status();

        if matches!(status, Ok(s) if s.success()) && out_path.exists() {
            encoded = true;
            break;
        }
        let _ = fs::remove_file(&out_path);
    }

    if !encoded {
        return Err(crate::tr!("Impossible de compresser le clip pour Discord", "Couldn't compress the clip for Discord"));
    }

    let game_name = prev_meta.as_ref().and_then(|m| m.game_name.clone());
    let custom_title = prev_meta.as_ref().and_then(|m| m.custom_title.clone());
    let markers = prev_meta
        .as_ref()
        .map(|m| m.markers.clone())
        .unwrap_or_default();

    save_meta_entry(
        &base,
        &filename,
        CaptureMetaEntry {
            footage_start: None,
            game_name: game_name.clone(),
            auto_captured: false,
            trigger_label: Some("Discord <10Mo".to_string()),
            pinned: false,
            custom_title: custom_title.clone(),
            markers: markers.clone(),
        },
    );

    let size_bytes = fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
    Ok(CaptureItem {
        footage_start: None,
        id: filename.clone(),
        filename,
        path: out_path.to_string_lossy().to_string(),
        kind: "clip".to_string(),
        created_at: ts,
        size_bytes,
        game_name,
        auto_captured: false,
        trigger_label: Some("Discord <10Mo".to_string()),
        pinned: false,
        custom_title,
        markers,
    })
}

/// Builds a pure RFC-7578 multipart/form-data body without needing extra reqwest cargo features.
pub fn build_multipart_form(
    boundary: &str,
    fields: &[(&str, &str)],
    file_field: &str,
    filename: &str,
    content_type: &str,
    file_bytes: &[u8],
) -> Vec<u8> {
    let mut body = Vec::with_capacity(file_bytes.len() + 512);
    for (k, v) in fields {
        body.extend_from_slice(
            format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n")
                .as_bytes(),
        );
    }
    let clean_name = filename.replace('"', "_");
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{file_field}\"; filename=\"{clean_name}\"\r\nContent-Type: {content_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(file_bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

#[cfg(target_os = "windows")]
fn copy_text_to_clipboard(text: &str) {
    let _ = crate::windows_native::copy_text(text);
}

#[cfg(target_os = "macos")]
fn copy_text_to_clipboard(text: &str) {
    if let Ok(mut child) = Command::new("pbcopy")
        .stdin(Stdio::piped())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn copy_text_to_clipboard(text: &str) {
    for (bin, args) in [("wl-copy", &[][..]), ("xclip", &["-selection", "clipboard"][..])] {
        if let Ok(mut child) = Command::new(bin).args(args).stdin(Stdio::piped()).spawn() {
            if let Some(mut stdin) = child.stdin.take() {
                use std::io::Write;
                let _ = stdin.write_all(text.as_bytes());
            }
            if matches!(child.wait(), Ok(s) if s.success()) {
                return;
            }
        }
    }
}

/// Uploads a clip or screenshot to an expiring direct-MP4 host (litterbox.catbox.moe primary, uguu.se fallback)
/// so the copied URL embeds an inline playable video player in Discord & browsers (like YouTube).
pub async fn share_clip_link(
    app: &AppHandle,
    path: String,
    expire_minutes: u32,
) -> Result<ShareLinkResult, String> {
    let base = captures_dir(app)?;
    let target = PathBuf::from(&path);
    let canon_base = fs::canonicalize(&base).map_err(|e| crate::tr!("Erreur dossier: {e}", "Folder error: {e}"))?;
    let canon_target = fs::canonicalize(&target).map_err(|e| crate::tr!("Fichier introuvable: {e}", "File not found: {e}"))?;
    if !canon_target.starts_with(&canon_base) {
        return Err(crate::tr!("Chemin de capture invalide", "Invalid capture path"));
    }

    let bytes = fs::read(&canon_target).map_err(|e| crate::tr!("Lecture impossible: {e}", "Can't read the file: {e}"))?;
    let filename = canon_target
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "clip.mp4".to_string());
    let mime = if filename.to_ascii_lowercase().ends_with(".png") {
        "image/png"
    } else {
        "video/mp4"
    };

    let mins = expire_minutes.clamp(60, 4320);
    let (litter_time, effective_mins) = if mins <= 60 {
        ("1h", 60)
    } else if mins <= 720 {
        ("12h", 720)
    } else if mins <= 1440 {
        ("24h", 1440)
    } else {
        ("72h", 4320)
    };

    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .user_agent("SteamLauncherClipStudio/1.0");
    if let Ok(ca_path) = std::env::var("SSL_CERT_FILE") {
        if let Ok(pem) = fs::read(ca_path) {
            if let Ok(cert) = reqwest::Certificate::from_pem(&pem) {
                builder = builder.add_root_certificate(cert);
            }
        }
    }
    let client = builder
        .build()
        .map_err(|e| crate::tr!("Client HTTP invalide: {e}", "HTTP client error: {e}"))?;

    let boundary = format!(
        "----SteamLauncherBoundary{:x}{}",
        now_unix(),
        FILE_SEQ.fetch_add(1, Ordering::Relaxed)
    );

    // Streamable when an account is set (videos only): a permanent page with a player.
    let settings = load_settings(app);
    if mime == "video/mp4" && !settings.streamable_email.trim().is_empty() {
        let password = crate::protect::unprotect(&settings.streamable_password).ok_or_else(|| {
            crate::tr!(
                "Mot de passe Streamable illisible : ressaisissez-le dans Paramètres → Captures",
                "Couldn't read the Streamable password: enter it again in Settings → Captures"
            )
        })?;
        let body = build_multipart_form(&boundary, &[], "file", &filename, mime, &bytes);
        let resp = client
            .post("https://api.streamable.com/upload")
            .basic_auth(settings.streamable_email.trim(), Some(password))
            .header("Content-Type", format!("multipart/form-data; boundary={boundary}"))
            .timeout(Duration::from_secs(600))
            .body(body)
            .send()
            .await
            .map_err(|e| crate::tr!("Envoi vers Streamable impossible : {e}", "Uploading to Streamable failed: {e}"))?;
        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            return Err(crate::tr!(
                "Streamable a refusé la connexion : vérifiez l'e-mail et le mot de passe",
                "Streamable rejected the login: check the email and password"
            ));
        }
        if !resp.status().is_success() {
            return Err(crate::tr!("Streamable HTTP {}", "Streamable HTTP {}", resp.status()));
        }
        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| crate::tr!("Réponse Streamable invalide : {e}", "Invalid Streamable response: {e}"))?;
        let code = json
            .get("shortcode")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| crate::tr!("Streamable n'a pas renvoyé de lien", "Streamable didn't return a link"))?;
        let url = format!("https://streamable.com/{code}");
        let res = ShareLinkResult {
            url: url.clone(),
            direct_url: url,
            provider: "streamable".to_string(),
            expire_minutes: 0,
            expires_at: 0,
        };
        copy_text_to_clipboard(&res.url);
        overlay::show_overlay_notification(
            app,
            "share",
            crate::tr!("Lien Streamable copié", "Streamable link copied"),
            res.url.clone(),
        );
        return Ok(res);
    }

    // 1. Primary: litterbox.catbox.moe -> returns direct video/mp4 URL (inline player in Discord & browsers)
    let litter_body = build_multipart_form(
        &boundary,
        &[("reqtype", "fileupload"), ("time", litter_time)],
        "fileToUpload",
        &filename,
        mime,
        &bytes,
    );
    if let Ok(resp) = client
        .post("https://litterbox.catbox.moe/resources/internals/api.php")
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(litter_body)
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(txt) = resp.text().await {
                let url = txt.trim().to_string();
                if url.starts_with("http") {
                    let res = ShareLinkResult {
                        url: url.clone(),
                        direct_url: url,
                        provider: "litterbox.catbox.moe".to_string(),
                        expire_minutes: effective_mins,
                        expires_at: now_unix().saturating_add((effective_mins as u64) * 60),
                    };
                    copy_text_to_clipboard(&res.url);
                    overlay::show_overlay_notification(
                        app,
                        "share",
                        crate::tr!("Lien vidéo copié ({litter_time})", "Video link copied ({litter_time})"),
                        res.url.clone(),
                    );
                    return Ok(res);
                }
            }
        }
    }

    // 2. Fallback: uguu.se -> direct .mp4 link (expires in 3h)
    let uguu_body = build_multipart_form(
        &boundary,
        &[],
        "files[]",
        &filename,
        mime,
        &bytes,
    );
    let resp = client
        .post("https://uguu.se/upload")
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(uguu_body)
        .send()
        .await
        .map_err(|e| crate::tr!("Échec envoi lien vidéo: {e}", "Uploading the video failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(crate::tr!("Serveur de partage HTTP {}", "Sharing server HTTP {}", resp.status()));
    }
    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| crate::tr!("Réponse partage invalide: {e}", "Invalid response from the sharing server: {e}"))?;
    let url = json
        .get("files")
        .and_then(|f| f.get(0))
        .and_then(|first| first.get("url"))
        .and_then(|u| u.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| s.starts_with("http"))
        .ok_or_else(|| crate::tr!("URL vidéo directe introuvable dans la réponse", "No direct video URL in the response"))?;

    let res = ShareLinkResult {
        url: url.clone(),
        direct_url: url,
        provider: "uguu.se".to_string(),
        expire_minutes: 180,
        expires_at: now_unix().saturating_add(180 * 60),
    };
    copy_text_to_clipboard(&res.url);
    overlay::show_overlay_notification(
        app,
        "share",
        crate::tr!("Lien vidéo copié (3h)", "Video link copied (3h)"),
        res.url.clone(),
    );
    Ok(res)
}

pub async fn send_capture_to_discord_webhook(app: &AppHandle, path: String) -> Result<String, String> {
    let settings = load_settings(app);
    let webhook = settings.discord_webhook_url.trim().to_string();
    if !(webhook.starts_with("https://discord.com/api/webhooks/")
        || webhook.starts_with("https://discordapp.com/api/webhooks/"))
    {
        return Err(crate::tr!(
            "Configurez d'abord une URL Webhook Discord valide dans Paramètres → Système",
            "First set a valid Discord webhook URL in Settings → System"
        ));
    }

    let base = captures_dir(app)?;
    let target = PathBuf::from(&path);
    let canon_base = fs::canonicalize(&base).map_err(|e| crate::tr!("Erreur dossier: {e}", "Folder error: {e}"))?;
    let canon_target = fs::canonicalize(&target).map_err(|e| crate::tr!("Fichier introuvable: {e}", "File not found: {e}"))?;
    if !canon_target.starts_with(&canon_base) {
        return Err(crate::tr!("Chemin de capture invalide", "Invalid capture path"));
    }

    let filename = canon_target
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "capture.mp4".to_string());
    let is_png = filename.to_ascii_lowercase().ends_with(".png");
    let mime = if is_png { "image/png" } else { "video/mp4" };

    let meta_map = load_meta_map(&base);
    let meta_entry = meta_map.get(&filename);

    let orig_size = fs::metadata(&canon_target).map(|m| m.len()).unwrap_or(0);
    let mut temp_file: Option<PathBuf> = None;

    let upload_bytes = if !is_png && orig_size > 9_600_000 && is_ffmpeg_available() {
        let duration = probe_duration_secs(&canon_target).max(2.0);
        let total_kbps = (8.8 * 8.0 * 1024.0) / duration;
        let video_kbps = (total_kbps - 96.0).clamp(250.0, 4500.0).round() as u32;
        let vrate = format!("{video_kbps}k");
        let maxrate = format!("{}k", (video_kbps * 12) / 10);
        let bufsize = format!("{}k", video_kbps * 2);
        let scale = if duration > 45.0 {
            "scale=-2:720"
        } else {
            "scale=-2:1080"
        };

        let tmp = std::env::temp_dir().join(format!(
            "sl_discord_{}_{}.mp4",
            now_unix(),
            FILE_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let mut encoded = false;
        for (codec, preset) in [("h264_nvenc", "p4"), ("libx264", "veryfast")] {
            let status = Command::new("ffmpeg")
                .args(["-y", "-hide_banner", "-loglevel", "error", "-i"])
                .arg(&canon_target)
                .args([
                    "-vf",
                    scale,
                    "-c:v",
                    codec,
                    "-preset",
                    preset,
                    "-b:v",
                    &vrate,
                    "-maxrate",
                    &maxrate,
                    "-bufsize",
                    &bufsize,
                    "-c:a",
                    "aac",
                    "-b:a",
                    "96k",
                    "-movflags",
                    "+faststart",
                ])
                .arg(&tmp)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .no_window()
                .status();
            if matches!(status, Ok(s) if s.success()) && tmp.exists() {
                encoded = true;
                break;
            }
            let _ = fs::remove_file(&tmp);
        }

        if encoded {
            temp_file = Some(tmp.clone());
            fs::read(&tmp).map_err(|e| crate::tr!("Lecture temporaire impossible: {e}", "Can't read the temporary file: {e}"))?
        } else {
            fs::read(&canon_target).map_err(|e| crate::tr!("Lecture impossible: {e}", "Can't read the file: {e}"))?
        }
    } else {
        fs::read(&canon_target).map_err(|e| crate::tr!("Lecture impossible: {e}", "Can't read the file: {e}"))?
    };

    if let Some(tmp) = temp_file {
        let _ = fs::remove_file(tmp);
    }

    if upload_bytes.len() > 24 * 1024 * 1024 {
        return Err(crate::tr!("Fichier trop volumineux pour le Webhook Discord", "File too large for the Discord webhook"));
    }

    let content_text = match (
        meta_entry.and_then(|m| m.custom_title.as_deref()),
        meta_entry.and_then(|m| m.game_name.as_deref()),
        meta_entry.and_then(|m| m.trigger_label.as_deref()),
    ) {
        (Some(title), Some(game), _) => format!("**{title}** · {game}"),
        (_, Some(game), Some(trig)) => format!("**{game}** · {trig}"),
        (_, Some(game), None) => format!("**{game}**"),
        (Some(title), None, _) => format!("**{title}**"),
        _ => crate::tr!("Capture partagée", "Capture shared"),
    };

    let payload_json = serde_json::json!({ "content": content_text }).to_string();
    let boundary = format!(
        "----SteamLauncherDiscord{:x}{}",
        now_unix(),
        FILE_SEQ.fetch_add(1, Ordering::Relaxed)
    );
    let body = build_multipart_form(
        &boundary,
        &[("payload_json", &payload_json)],
        "files[0]",
        &filename,
        mime,
        &upload_bytes,
    );

    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .user_agent("SteamLauncherWebhook/1.0");
    if let Ok(ca_path) = std::env::var("SSL_CERT_FILE") {
        if let Ok(pem) = fs::read(ca_path) {
            if let Ok(cert) = reqwest::Certificate::from_pem(&pem) {
                builder = builder.add_root_certificate(cert);
            }
        }
    }
    let client = builder
        .build()
        .map_err(|e| crate::tr!("Client HTTP invalide: {e}", "HTTP client error: {e}"))?;

    let resp = client
        .post(&webhook)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(body)
        .send()
        .await
        .map_err(|e| crate::tr!("Échec envoi Discord: {e}", "Sending to Discord failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Webhook Discord HTTP {}", resp.status()));
    }

    overlay::show_overlay_notification(
        app,
        "share",
        crate::tr!("Envoyé sur Discord", "Sent to Discord"),
        meta_entry
            .and_then(|m| m.game_name.clone())
            .unwrap_or(filename),
    );
    Ok(crate::tr!("Envoyé sur Discord", "Sent to Discord"))
}

/// Copies the actual video/image file onto the Windows file-drop clipboard (direct Ctrl+V in Discord).
pub fn copy_capture_to_clipboard(app: &AppHandle, path: String) -> Result<(), String> {
    let base = captures_dir(app)?;
    let target = PathBuf::from(&path);
    let canon_base = fs::canonicalize(&base).map_err(|e| crate::tr!("Erreur dossier: {e}", "Folder error: {e}"))?;
    let canon_target = fs::canonicalize(&target).map_err(|e| crate::tr!("Fichier introuvable: {e}", "File not found: {e}"))?;
    if !canon_target.starts_with(&canon_base) {
        return Err(crate::tr!("Chemin de capture invalide", "Invalid capture path"));
    }

    let raw = canon_target.to_string_lossy().to_string();
    let clean_path = raw.strip_prefix(r"\\?\").unwrap_or(&raw).to_string();

    #[cfg(target_os = "windows")]
    {
        crate::windows_native::copy_file(&clean_path)
            .map_err(|e| crate::tr!("Impossible de copier le fichier dans le presse-papiers : {e}", "Couldn't copy the file to the clipboard: {e}"))
    }

    #[cfg(not(target_os = "windows"))]
    {
        copy_text_to_clipboard(&clean_path);
        Ok(())
    }
}

pub fn toggle_pin_capture(app: &AppHandle, filename: String) -> Result<bool, String> {
    let dir = captures_dir(app)?;
    let mut map = load_meta_map(&dir);
    let entry = map.entry(filename).or_default();
    entry.pinned = !entry.pinned;
    let next = entry.pinned;
    save_meta_map(&dir, &map);
    Ok(next)
}

pub fn rename_capture(
    app: &AppHandle,
    filename: String,
    title: String,
) -> Result<Option<String>, String> {
    let dir = captures_dir(app)?;
    let mut map = load_meta_map(&dir);
    let entry = map.entry(filename).or_default();
    let clean = title.trim().to_string();
    entry.custom_title = if clean.is_empty() { None } else { Some(clean) };
    let out = entry.custom_title.clone();
    save_meta_map(&dir, &map);
    Ok(out)
}

pub fn take_screenshot(app: &AppHandle) -> Result<CaptureItem, String> {
    // macOS and Linux use native screenshot tools; Linux falls back to ffmpeg on its own
    if cfg!(target_os = "windows") && !is_ffmpeg_available() {
        return Err(crate::tr!("FFmpeg introuvable dans le PATH système", "FFmpeg was not found in the system PATH"));
    }

    let cap_cfg = load_settings(app).capture;
    let draw_mouse = if cap_cfg.include_cursor { "1" } else { "0" };

    let out_dir = captures_dir(app)?;
    let ts = now_unix();
    let seq = FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let filename = format!("screen_{ts}_{seq}.png");
    let out_path = out_dir.join(&filename);

    #[cfg(target_os = "windows")]
    {
        let status = Command::new("ffmpeg")
            .args([
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "gdigrab",
                "-framerate",
                "1",
                "-draw_mouse",
                draw_mouse,
                "-i",
                "desktop",
                "-frames:v",
                "1",
            ])
            .arg(&out_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .no_window()
            .status()
            .map_err(|e| crate::tr!("Erreur FFmpeg screenshot: {e}", "FFmpeg screenshot error: {e}"))?;

        if !status.success() || !out_path.exists() {
            return Err(crate::tr!("Échec de la capture d'écran", "Screenshot failed"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = draw_mouse;
        let mut args = vec!["-x"];
        if cap_cfg.include_cursor {
            args.push("-C");
        }
        let status = Command::new("screencapture")
            .args(&args)
            .arg(&out_path)
            .status()
            .map_err(|e| format!("screencapture error: {e}"))?;
        if !status.success() || !out_path.exists() {
            return Err(crate::tr!("Échec de la capture d'écran", "Screenshot failed"));
        }
    }

    #[cfg(target_os = "linux")]
    {
        let mut ok = false;
        let cursor = cap_cfg.include_cursor;
        let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        let tools: Vec<(&str, Vec<std::ffi::OsString>)> = {
            let p = out_path.as_os_str().to_owned();
            let mut v: Vec<(&str, Vec<std::ffi::OsString>)> = Vec::new();
            if wayland {
                let mut g: Vec<std::ffi::OsString> = Vec::new();
                if cursor {
                    g.push("-c".into());
                }
                g.push(p.clone());
                v.push(("grim", g));
            }
            v.push(("spectacle", vec!["-b".into(), "-n".into(), "-f".into(), "-o".into(), p.clone()]));
            v.push(("gnome-screenshot", {
                let mut g: Vec<std::ffi::OsString> = Vec::new();
                if cursor {
                    g.push("-p".into());
                }
                g.push("-f".into());
                g.push(p.clone());
                g
            }));
            v
        };
        for (bin, args) in tools {
            let status = Command::new(bin)
                .args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            if matches!(status, Ok(s) if s.success()) && out_path.exists() {
                ok = true;
                break;
            }
        }
        if !ok {
            let mut args: Vec<String> = vec!["-y".into(), "-hide_banner".into(), "-loglevel".into(), "error".into()];
            args.extend(video_input_args("1", draw_mouse));
            args.extend(["-frames:v".into(), "1".into()]);
            let status = Command::new("ffmpeg")
                .args(&args)
                .arg(&out_path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| crate::tr!("Erreur FFmpeg screenshot: {e}", "FFmpeg screenshot error: {e}"))?;
            ok = status.success() && out_path.exists();
        }
        if !ok {
            return Err(crate::tr!("Échec de la capture d'écran", "Screenshot failed"));
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = draw_mouse;
        return Err(crate::tr!("Capture d'écran non supportée sur cette plateforme", "Screenshots are not supported on this platform"));
    }

    let game_name = detect_active_game_name(app);
    if game_name.is_some() {
        save_meta_entry(
            &out_dir,
            &filename,
            CaptureMetaEntry {
                footage_start: None,
                game_name: game_name.clone(),
                auto_captured: false,
                trigger_label: None,
                pinned: false,
                custom_title: None,
                markers: Vec::new(),
            },
        );
    }
    enforce_storage_limit(app);

    let size_bytes = fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
    Ok(CaptureItem {
        footage_start: None,
        id: filename.clone(),
        filename,
        path: out_path.to_string_lossy().to_string(),
        kind: "screenshot".to_string(),
        created_at: ts,
        size_bytes,
        game_name,
        auto_captured: false,
        trigger_label: None,
        pinned: false,
        custom_title: None,
        markers: Vec::new(),
    })
}

pub fn list_captures(app: &AppHandle) -> Vec<CaptureItem> {
    let Ok(dir) = captures_dir(app) else {
        return Vec::new();
    };
    let meta_map = load_meta_map(&dir);
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };

    let mut items = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        let kind = match ext.as_str() {
            "png" | "jpg" | "jpeg" | "webp" => "screenshot",
            "mp4" | "mkv" => "clip",
            _ => continue,
        };

        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let created_at = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let filename = entry.file_name().to_string_lossy().to_string();
        let cap_meta = meta_map.get(&filename);

        items.push(CaptureItem {
            id: filename.clone(),
            filename,
            path: path.to_string_lossy().to_string(),
            kind: kind.to_string(),
            created_at,
            size_bytes: meta.len(),
            game_name: cap_meta.and_then(|m| m.game_name.clone()),
            auto_captured: cap_meta.map(|m| m.auto_captured).unwrap_or(false),
            trigger_label: cap_meta.and_then(|m| m.trigger_label.clone()),
            pinned: cap_meta.map(|m| m.pinned).unwrap_or(false),
            custom_title: cap_meta.and_then(|m| m.custom_title.clone()),
            markers: cap_meta.map(|m| m.markers.clone()).unwrap_or_default(),
            footage_start: cap_meta.and_then(|m| m.footage_start),
        });
    }

    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    items
}

pub fn delete_capture(app: &AppHandle, path: String) -> Result<(), String> {
    let base = captures_dir(app)?;
    let target = PathBuf::from(&path);
    let canon_base = fs::canonicalize(&base).map_err(|e| crate::tr!("Erreur dossier: {e}", "Folder error: {e}"))?;
    let canon_target = fs::canonicalize(&target).map_err(|e| crate::tr!("Fichier introuvable: {e}", "File not found: {e}"))?;

    if !canon_target.starts_with(&canon_base) {
        return Err(crate::tr!("Chemin de capture invalide", "Invalid capture path"));
    }
    let fname = canon_target
        .file_name()
        .map(|s| s.to_string_lossy().to_string());
    crate::platform::move_to_trash(&canon_target)?;
    if let Some(f) = fname {
        remove_meta_entry(&base, &f);
    }
    Ok(())
}

pub fn open_captures_folder(app: &AppHandle) -> Result<(), String> {
    let dir = captures_dir(app)?;
    crate::platform::open_folder(&dir)
}

/// What a shortcut does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Clip,
    Screenshot,
    Bookmark,
}

impl CaptureSettings {
    fn hotkey(&self, action: Action) -> &str {
        match action {
            Action::Clip => self.clip_hotkey.trim(),
            Action::Screenshot => self.screenshot_hotkey.trim(),
            Action::Bookmark => self.bookmark_hotkey.trim(),
        }
    }
}

/// The error to show when a hotkey the player just chose can't be used. One
/// that was already set and is taken by another app doesn't block the rest.
pub fn refused_choice(problems: &[(Action, String)], before: &CaptureSettings, after: &CaptureSettings) -> Option<String> {
    problems
        .iter()
        .find(|(action, _)| !before.hotkey(*action).eq_ignore_ascii_case(after.hotkey(*action)))
        .map(|(_, message)| message.clone())
}

/// Registers the hotkeys that can be. Those that can't (invalid, or taken by
/// another app) are returned with the reason; the others work.
pub fn sync_global_shortcuts(app: &AppHandle, settings: &CaptureSettings) -> Result<Vec<(Action, String)>, String> {
    let gs = app.global_shortcut();

    // With clipping off only the screenshot hotkey stays registered.
    let clip_str = if settings.clips_enabled { settings.clip_hotkey.trim() } else { "" };
    let screen_str = settings.screenshot_hotkey.trim();
    let bm_str = if settings.clips_enabled { settings.bookmark_hotkey.trim() } else { "" };

    if !clip_str.is_empty() && clip_str.eq_ignore_ascii_case(screen_str) {
        return Err(crate::tr!("Les raccourcis Clip et Screenshot doivent être différents", "The Clip and Screenshot hotkeys must be different"));
    }
    if !bm_str.is_empty()
        && (bm_str.eq_ignore_ascii_case(clip_str) || bm_str.eq_ignore_ascii_case(screen_str))
    {
        return Err(crate::tr!("Le raccourci Marqueur doit être différent de Clip et Screenshot", "The Bookmark hotkey must differ from Clip and Screenshot"));
    }

    let _ = gs.unregister_all();
    let register_opt = |raw: &str, label: &str| -> Result<Option<Shortcut>, String> {
        if raw.is_empty() {
            return Ok(None);
        }
        // A mouse button: read during games only (game_keys.rs).
        #[cfg(target_os = "windows")]
        if crate::game_keys::is_mouse(raw) {
            return Ok(None);
        }
        let sc = Shortcut::from_str(raw)
            .map_err(|_| crate::tr!("Raccourci {label} invalide: {raw}", "Invalid {label} hotkey: {raw}"))?;
        gs.register(sc)
            .map_err(|e| crate::tr!("Impossible d'enregistrer {raw}: {e}", "Couldn't register {raw}: {e}"))?;
        Ok(Some(sc))
    };

    let mut problems = Vec::new();
    let mut register = |raw: &str, label: &str, action: Action| {
        register_opt(raw, label).unwrap_or_else(|e| {
            problems.push((action, e));
            None
        })
    };
    let clip_shortcut = register(clip_str, "Clip", Action::Clip);
    let screenshot_shortcut = register(screen_str, "Screenshot", Action::Screenshot);
    let bookmark_shortcut = register(bm_str, &crate::tr!("Marqueur", "Bookmark"), Action::Bookmark);

    let mut reg = hotkey_mutex().lock().unwrap_or_else(|e| e.into_inner());
    reg.clip_shortcut = clip_shortcut;
    reg.screenshot_shortcut = screenshot_shortcut;
    reg.bookmark_shortcut = bookmark_shortcut;
    drop(reg);
    #[cfg(target_os = "windows")]
    crate::game_keys::bind(&[(clip_str, Action::Clip), (screen_str, Action::Screenshot), (bm_str, Action::Bookmark)]);
    Ok(problems)
}

pub fn handle_global_shortcut(app: &AppHandle, shortcut: &Shortcut) {
    let action = {
        let reg = hotkey_mutex().lock().unwrap_or_else(|e| e.into_inner());
        if reg.clip_shortcut.as_ref() == Some(shortcut) {
            Action::Clip
        } else if reg.screenshot_shortcut.as_ref() == Some(shortcut) {
            Action::Screenshot
        } else if reg.bookmark_shortcut.as_ref() == Some(shortcut) {
            Action::Bookmark
        } else {
            return;
        }
    };
    run_shortcut(app, action);
}

pub fn run_shortcut(app: &AppHandle, action: Action) {
    #[cfg(target_os = "windows")]
    if crate::game_keys::already_done(action) {
        return;
    }
    let app_handle = app.clone();
    std::thread::spawn(move || {
        let sound = load_settings(&app_handle).capture.sound_feedback;
        if action == Action::Bookmark {
            add_timeline_bookmark(&app_handle, Some(crate::tr!("Marqueur F10", "F10 bookmark")), "bookmark");
            if sound {
                crate::overlay::play_chime("screenshot");
            }
            let _ = app_handle.emit(
                "capture-notice",
                CaptureNoticePayload {
                    message: crate::tr!("Marqueur posé sur le replay", "Bookmark placed on the replay"),
                    kind: "screenshot".to_string(),
                    play_sound: false,
                },
            );
        } else if action == Action::Clip {
            save_clip_with_feedback(&app_handle);
        } else {
            screenshot_with_feedback(&app_handle);
        }
    });
}

/// Saves a replay clip and reports it (overlay, toast, sound) like the hotkey does.
pub fn save_clip_with_feedback(app: &AppHandle) {
    notify_capture_result(
        app,
        save_replay_clip(app),
        "clip",
        crate::tr!("Clip sauvegardé", "Clip saved"),
    );
}

/// Takes a screenshot and reports it like the hotkey does.
pub fn screenshot_with_feedback(app: &AppHandle) {
    notify_capture_result(
        app,
        take_screenshot(app),
        "screenshot",
        crate::tr!("Screenshot enregistré", "Screenshot saved"),
    );
}

fn notify_capture_result(app: &AppHandle, result: Result<CaptureItem, String>, kind: &str, message: String) {
    match result {
        Ok(item) => {
            // Native chime: heard in-game, even in exclusive fullscreen.
            if load_settings(app).capture.sound_feedback {
                crate::overlay::play_chime(kind);
            }
            overlay::show_overlay_notification(
                app,
                kind,
                message.clone(),
                item.game_name
                    .clone()
                    .unwrap_or_else(|| item.filename.clone()),
            );
            let _ = app.emit("capture-created", item);
            let _ = app.emit(
                "capture-notice",
                CaptureNoticePayload {
                    message,
                    kind: kind.to_string(),
                    play_sound: false,
                },
            );
        }
        Err(err) => {
            let _ = app.emit(
                "capture-notice",
                CaptureNoticePayload {
                    message: err,
                    kind: "error".to_string(),
                    play_sound: false,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(label: &str, sound: bool) -> PipelineSpec {
        PipelineSpec { label: label.into(), sys: None, has_audio: sound, has_mic: false, args: Vec::new() }
    }

    #[test]
    fn a_fallback_gives_way_to_what_stalled() {
        let (best, sound, other, fallback) = (spec("A", true), spec("B", true), spec("C", true), spec("B", false));
        let labels = |v: Vec<&PipelineSpec>| v.iter().map(|s| (s.label.clone(), s.has_audio)).collect::<Vec<_>>();
        assert_eq!(
            labels(second_chances(&[&best, &other, &sound], &fallback)),
            [("A".into(), true), ("C".into(), true), ("B".into(), true), ("B".into(), false)]
        );
        // Already in the first ones: not twice.
        assert_eq!(labels(second_chances(&[&sound], &fallback)), [("B".into(), true), ("B".into(), false)]);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_sound_needs_no_device() {
        assert_eq!(resolve_system_audio_device("auto", &[]).as_deref(), Some(SYSTEM_SOUND));
        assert_eq!(resolve_system_audio_device("Unplugged", &["Other".into()]).as_deref(), Some(SYSTEM_SOUND));
        assert_eq!(resolve_system_audio_device("Other", &["Other".into()]).as_deref(), Some("Other"));
        assert_eq!(resolve_system_audio_device("none", &["Other".into()]), None);
        // The mic opens first, so the PC's sound starts with the picture.
        let (inputs, _, _) = audio_graph(0, Some(SYSTEM_SOUND), Some("Mic"), false, false);
        let mic = inputs.iter().position(|a| a == "audio=Mic");
        assert!(mic.is_some() && mic < inputs.iter().position(|a| a == "pipe:0"));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn the_games_window_comes_first_on_nvidia() {
        let window = Some(GameWindow { hwnd: 42, size: (2560, 1440), height: Some(1080) });
        let specs = build_video_pipelines(60, "h264", "0", "23", Some("scale=-2:1080"), Some(SYSTEM_SOUND), None, false, false, window);
        let first = &specs[0];
        assert!(first.label.starts_with(WINDOW_LABEL) && first.has_audio);
        let graph = first.args.join(" ");
        assert!(graph.contains("gfxcapture=hwnd=42:max_framerate=60:capture_cursor=0:resize_mode=scale_aspect:width=1920:height=1080"), "{graph}");
        assert!(graph.contains("vendor_id=0x10de") && !graph.contains("hwdownload"));
        // A smaller window isn't enlarged.
        let small = GameWindow { hwnd: 42, size: (1280, 720), height: Some(1080) };
        assert!(!window_pipeline_chain(&small, 60, "1").contains("width"));
    }

    #[test]
    fn separate_sound_comes_after_the_mix() {
        let maps = |sys, mic, separate| {
            let (_, chains, maps) = audio_graph(0, sys, mic, false, separate);
            let tracks: Vec<String> = maps.iter().filter(|m| m.starts_with('[')).cloned().collect();
            // Every named output is used once: ffmpeg refuses the others.
            assert!(tracks.iter().all(|t| chains[0].contains(t.as_str())));
            tracks
        };
        assert_eq!(maps(Some("s"), Some("m"), true), ["[aout]", "[st]", "[mt]"]);
        assert_eq!(maps(Some("s"), Some("m"), false), ["[aout]"]);
        // A single source: nothing to separate.
        assert_eq!(maps(Some("s"), None, true), ["[aout]"]);
    }

    #[test]
    fn reads_the_clip_test_reports() {
        let black = "[Parsed_blackframe_2 @ 0] frame:0 pblack:100 pts:0\n[Parsed_blackframe_2 @ 0] frame:1 pblack:100 pts:1\nframe=    2 fps=0.0 q=-0.0 Lsize=N/A";
        assert_eq!(count_black_frames(black), (2, 2));
        assert_eq!(count_black_frames("frame=   10 fps=0.0 q=-0.0"), (10, 0));
        assert_eq!(count_black_frames("Error opening input"), (0, 0));
        assert_eq!(loudest_db("[Parsed_volumedetect_0 @ 0] max_volume: -28.6 dB"), Some(-28.6));
        assert_eq!(loudest_db("Output file does not contain any stream"), None);
    }

    /// Real screen and sound of this PC, in a temporary folder that is removed.
    /// Run by hand: cargo test records_with_sound -- --ignored --nocapture
    #[cfg(target_os = "windows")]
    #[test]
    #[ignore]
    fn records_with_sound() {
        let dir = std::env::temp_dir().join(format!("kuro-sound-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let specs = build_video_pipelines(60, "h264", "1", "23", None, Some(SYSTEM_SOUND), None, false, false, None);
        let mut child = try_pipeline(&specs[0], "60", "30", &dir).map_err(|e| e.message).unwrap();
        let begin = Instant::now();
        overlay::play_chime("clip");
        std::thread::sleep(Duration::from_secs(8));
        let _ = child.kill();
        let _ = child.wait();
        let mut files: Vec<_> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "ts")).collect();
        files.sort();
        println!("{} after {:?}", specs[0].label, begin.elapsed());
        for f in &files {
            let out = Command::new("ffmpeg").args(["-hide_banner", "-i"]).arg(f).args(["-vn", "-af", "volumedetect", "-f", "null", "-"]).output().unwrap();
            println!("{:?} loudest {:?} dB", f.file_name().unwrap(), loudest_db(&String::from_utf8_lossy(&out.stderr)));
            let probe = Command::new("ffprobe").args(["-v", "error", "-show_entries", "stream=codec_type,start_time,duration", "-of", "csv=p=0"]).arg(f).output().unwrap();
            println!("  {}", String::from_utf8_lossy(&probe.stdout).split_whitespace().collect::<Vec<_>>().join(" | "));
        }
        let _ = fs::remove_dir_all(&dir);
    }

    fn at(secs: f64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs_f64(1_000_000.0 + secs)
    }

    fn files(written: &[f64]) -> Vec<(SystemTime, PathBuf)> {
        written.iter().enumerate().map(|(i, t)| (at(*t), PathBuf::from(format!("seg_{i:03}.ts")))).collect()
    }

    #[test]
    fn pieces_cover_the_time_they_were_recorded() {
        // Cut at the first key frame after 3 s: 3.4 s pieces. The last one is being written.
        let t = segment_timeline(files(&[3.4, 6.8, 10.2, 11.9]), at(12.0));
        assert_eq!(t.len(), 4);
        assert!((t[1].secs() - 3.4).abs() < 1e-6 && !t[1].open);
        assert!(t[3].open && (t[3].secs() - 1.5).abs() < 1e-6);
        // Kills at 5 s and 11 s, in a clip starting at 0.4 s (the first piece's length is assumed).
        assert!((position_in_clip(&t, at(5.0)).unwrap() - 4.6).abs() < 1e-6);
        assert!((position_in_clip(&t, at(11.0)).unwrap() - 10.6).abs() < 1e-6);
        assert_eq!(position_in_clip(&t, at(20.0)), None);
        assert_eq!(position_in_clip(&t, at(0.1)), None);
    }

    #[test]
    fn open_piece_is_known_without_a_fresh_write_time() {
        // Windows: the open file keeps the time it was opened, 2 s ago.
        let t = segment_timeline(files(&[3.0, 6.0, 9.0, 9.02]), at(11.0));
        assert!(t[3].open && (t[3].secs() - 1.7).abs() < 1e-6);
        // Opened a moment ago: nothing to read in it yet.
        assert_eq!(segment_timeline(files(&[3.0, 6.0, 9.0, 9.02]), at(9.1)).len(), 3);
        // Not listed at all: the clip just ends with the last closed piece.
        let t = segment_timeline(files(&[3.0, 6.0, 9.0]), at(10.5));
        assert!(!t[2].open && t[2].end == at(9.0));
    }

    #[test]
    fn moments_in_a_part_left_out_have_no_place() {
        let mut t = segment_timeline(files(&[3.0, 6.0, 9.0, 12.0]), at(14.0));
        t.remove(1);
        assert_eq!(position_in_clip(&t, at(4.0)), None);
        assert!((position_in_clip(&t, at(7.0)).unwrap() - 4.0).abs() < 1e-6);
    }

    #[test]
    fn the_same_kill_is_bookmarked_once() {
        let mut m = Vec::new();
        assert!(insert_marker(&mut m, 8.0, "Kill", "autoclip"));
        assert!(!insert_marker(&mut m, 8.4, "Kill", "autoclip"));
        assert!(insert_marker(&mut m, 5.0, "Kill", "autoclip"));
        assert!(insert_marker(&mut m, 8.1, "Voice", "bookmark"));
        assert_eq!(m.iter().map(|x| x.time_sec).collect::<Vec<_>>(), [5.0, 8.0, 8.1]);
    }

    /// Records a black picture with a white flash the way the replay does, cuts
    /// a clip while a piece is still being written, and compares where the flash
    /// is with where its bookmark goes (needs ffmpeg, 20 s):
    /// `cargo test --lib bookmark_lands_on_the_flash -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn bookmark_lands_on_the_flash() {
        let dir = std::env::temp_dir().join(format!("kuro-flash-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let flash = 13.0;
        let mut rec = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-re", "-f", "lavfi", "-i"])
            .arg(format!("color=black:s=320x180:r=30,drawbox=c=white:t=fill:enable='between(t,{flash},{flash}+0.3)'"))
            // A key frame every 1.7 s, like a 60 fps capture that only reaches 35.
            .args(["-c:v", "libx264", "-preset", "ultrafast", "-tune", "zerolatency", "-g", "51", "-sc_threshold", "0"])
            .args(["-flush_packets", "1", "-f", "segment", "-segment_time", "3", "-segment_format", "mpegts", "-reset_timestamps", "1"])
            .arg(dir.join("seg_%03d.ts"))
            .spawn()
            .unwrap();
        let first = dir.join("seg_000.ts");
        while !first.exists() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let started = SystemTime::now();
        std::thread::sleep(Duration::from_secs_f64(flash + 1.3));
        let now = SystemTime::now();
        let segments = replay_segments(&dir, now).unwrap();
        fs::write(dir.join("list.txt"), concat_list(&segments)).unwrap();
        let clip = dir.join("clip.mp4");
        let ok = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-fflags", "+genpts", "-f", "concat", "-safe", "0", "-i"])
            .arg(dir.join("list.txt"))
            .args(["-c", "copy"])
            .arg(&clip)
            .status()
            .unwrap()
            .success();
        let _ = rec.kill();
        let _ = rec.wait();
        assert!(ok);
        let out = Command::new("ffmpeg")
            .args(["-hide_banner", "-i"])
            .arg(&clip)
            .args(["-vf", "select='gt(scene,0.3)',showinfo", "-f", "null", "-"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stderr).to_string();
        let shown: f64 = text.split("pts_time:").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
        let event = started + Duration::from_secs_f64(flash);
        let marked = position_in_clip(&segments, event).unwrap();
        // How it was placed before, every piece counted as 3 s: the open one
        // too in an auto-clip, by its real length in a clip saved with the hotkey.
        let since = now.duration_since(event).unwrap().as_secs_f64();
        let auto = segments.len() as f64 * 3.0 - since;
        let hotkey = (segments.len() - 1) as f64 * 3.0 + segments.last().unwrap().secs() - since;
        let _ = fs::remove_dir_all(&dir);
        println!("flash at {shown:.2} s, bookmark at {marked:.2} s (before this change: auto-clip {auto:.2} s, hotkey {hotkey:.2} s)");
        assert!((shown - marked).abs() < 0.4, "{shown} vs {marked}");
    }

    #[test]
    fn primary_monitor_from_xrandr() {
        let raw = "Monitors: 2\n 0: +DP-2 2560/600x1440/330+2560+0  DP-2\n 1: +*DP-3 1920/600x1080/330+0+360  DP-3\n";
        assert_eq!(parse_primary_monitor(raw), Some((1920, 1080, 0, 360)));
        let none_primary = "Monitors: 1\n 0: +HDMI-1 1920/530x1080/300+0+0  HDMI-1\n";
        assert_eq!(parse_primary_monitor(none_primary), Some((1920, 1080, 0, 0)));
        assert_eq!(parse_primary_monitor(""), None);
    }

    #[test]
    fn test_build_multipart_form_format() {
        let body = build_multipart_form(
            "TESTBOUNDARY",
            &[("expire", "600")],
            "file",
            "ace_clip.mp4",
            "video/mp4",
            b"FAKE_MP4",
        );
        let text = String::from_utf8_lossy(&body);
        assert!(text.contains("--TESTBOUNDARY\r\nContent-Disposition: form-data; name=\"expire\"\r\n\r\n600\r\n"));
        assert!(text.contains("filename=\"ace_clip.mp4\"\r\nContent-Type: video/mp4\r\n\r\nFAKE_MP4\r\n--TESTBOUNDARY--\r\n"));
    }
}

#[cfg(test)]
mod hotkey_tests {
    use super::*;

    #[test]
    fn a_taken_hotkey_only_blocks_its_own_change() {
        let before = CaptureSettings::default();
        let taken = vec![(Action::Clip, "taken".to_string())];
        // Another setting changes: saved, even with the clip key taken elsewhere.
        let mut after = CaptureSettings { valorant_riot_check: true, ..Default::default() };
        assert_eq!(refused_choice(&taken, &before, &after), None);
        // Choosing a free key for another action is fine too.
        after.screenshot_hotkey = "Ctrl+Shift+F7".into();
        assert_eq!(refused_choice(&taken, &before, &after), None);
        // Choosing the taken key itself is refused, with the reason.
        after.clip_hotkey = "Ctrl+Shift+F6".into();
        assert_eq!(refused_choice(&taken, &before, &after).as_deref(), Some("taken"));
    }
}
