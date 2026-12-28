//! Anonymous usage stats, so the team knows how many people use Kuro and what
//! they play: a random id per install (no account, no name, no IP stored),
//! the version, OS and update channel, plus game launches, play time and
//! clips. Off with Settings → "Share anonymous usage stats". Team builds
//! (debug or KURO_INTERNAL) never send anything.
//!
//! Server: stats-worker/ (Cloudflare Worker + D1, https://stats.kurolauncher.xyz).

use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::AppHandle;

use crate::storage::{load_settings, lock_settings, save_settings_to_disk};

const ENDPOINT: &str = "https://stats.kurolauncher.xyz/v1/events";

/// Day ("2026-12-20") the "active" event was last sent: one per day.
static LAST_ACTIVE_DAY: Mutex<String> = Mutex::new(String::new());

fn enabled(app: &AppHandle) -> bool {
    !cfg!(debug_assertions) && !crate::build_kind::internal() && load_settings(app).usage_stats
}

/// This install's random id, created on first use.
fn install_id(app: &AppHandle) -> String {
    let _edit = lock_settings();
    let mut settings = load_settings(app);
    if settings.install_id.is_empty() {
        settings.install_id = uuid::Uuid::new_v4().to_string();
        let _ = save_settings_to_disk(app, &settings);
    }
    settings.install_id
}

fn send(app: &AppHandle, events: Vec<Value>) {
    if !enabled(app) || events.is_empty() {
        return;
    }
    let body = json!({
        "install": install_id(app),
        "version": app.package_info().version.to_string(),
        "os": std::env::consts::OS,
        "channel": load_settings(app).update_channel,
        "events": events,
    });
    tauri::async_runtime::spawn(async move {
        let Ok(client) = reqwest::Client::builder().timeout(std::time::Duration::from_secs(10)).build() else { return };
        // Best effort: a lost event is never retried or queued.
        let _ = client.post(ENDPOINT).json(&body).send().await;
    });
}

fn today() -> String {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0);
    days.to_string()
}

/// Kuro started, then "active" once a day while it keeps running (in the tray).
pub fn start(app: &AppHandle) {
    *LAST_ACTIVE_DAY.lock().unwrap_or_else(|e| e.into_inner()) = today();
    send(app, vec![json!({ "type": "start" })]);
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
        let day = today();
        let mut last = LAST_ACTIVE_DAY.lock().unwrap_or_else(|e| e.into_inner());
        if *last != day {
            *last = day;
            drop(last);
            send(&app, vec![json!({ "type": "active" })]);
        }
    });
}

/// A game started from Kuro: which launcher and which game.
pub fn game_launched(app: &AppHandle, source: &str, game: &str) {
    send(app, vec![json!({ "type": "launch", "source": source, "game": game })]);
}

/// A play session ended (minutes played).
pub fn session(app: &AppHandle, game: &str, minutes: u64) {
    if minutes > 0 {
        send(app, vec![json!({ "type": "session", "game": game, "value": minutes })]);
    }
}

/// A clip was saved, automatically or by the player.
pub fn clip(app: &AppHandle, auto: bool, game: Option<&str>) {
    send(app, vec![json!({ "type": "clip", "source": if auto { "auto" } else { "manual" }, "game": game })]);
}
