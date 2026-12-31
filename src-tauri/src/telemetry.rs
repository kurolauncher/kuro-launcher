//! Usage stats, sent only once the player said yes (asked at the first start),
//! so the team knows how many people use Kuro and what
//! they play: a random id per install (no account, no name, no IP stored),
//! the version, OS and update channel, plus game launches, play time and
//! clips. Games kept out of the Discord status are never sent. Changed
//! any time in Settings → "Share usage stats". Team builds (debug or
//! KURO_INTERNAL) never send anything.
//!
//! Server: stats-worker/ (Cloudflare Worker + D1, https://stats.kurolauncher.xyz).

use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::AppHandle;

use crate::models::{AppSettings, Game};
use crate::storage::{load_settings, lock_settings, save_settings_to_disk};

const ENDPOINT: &str = "https://stats.kurolauncher.xyz/v1/events";

/// Day ("2026-12-20") the "active" event was last sent: one per day.
static LAST_ACTIVE_DAY: Mutex<String> = Mutex::new(String::new());

fn enabled(app: &AppHandle) -> bool {
    !cfg!(debug_assertions) && !crate::build_kind::internal() && load_settings(app).stats_allowed()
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
    started(app);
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

/// Kuro is running (also sent right after a first "yes").
pub fn started(app: &AppHandle) {
    send(app, vec![json!({ "type": "start" })]);
}

/// Whether a library game with this title is kept out of the Discord status.
/// By title, because the watcher and the clips know a running game only by its name.
fn is_hidden(title: &str, games: &[Game], settings: &AppSettings) -> bool {
    games
        .iter()
        .any(|g| g.name.eq_ignore_ascii_case(title) && crate::discord_rpc::hidden_from_status(g, settings))
}

/// Sends an event about a game, unless the player hides that game.
fn send_for_game(app: &AppHandle, game: Option<&str>, event: Value) {
    if !enabled(app) {
        return;
    }
    if game.is_some_and(|t| is_hidden(t, &crate::commands::get_games_cached(app), &load_settings(app))) {
        return;
    }
    send(app, vec![event]);
}

/// A game started from Kuro: which launcher and which game.
pub fn game_launched(app: &AppHandle, source: &str, game: &str) {
    send_for_game(app, Some(game), json!({ "type": "launch", "source": source, "game": game }));
}

/// A play session ended (minutes played).
pub fn session(app: &AppHandle, game: &str, minutes: u64) {
    if minutes > 0 {
        send_for_game(app, Some(game), json!({ "type": "session", "game": game, "value": minutes }));
    }
}

/// A clip was saved, automatically or by the player.
pub fn clip(app: &AppHandle, auto: bool, game: Option<&str>) {
    let source = if auto { "auto" } else { "manual" };
    send_for_game(app, game, json!({ "type": "clip", "source": source, "game": game }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str, name: &str) -> Game {
        serde_json::from_value(json!({
            "id": id, "appid": null, "name": name, "source": "epic", "size_on_disk": 0,
            "last_played": 0, "playtime_minutes": 0, "playtime_2weeks_minutes": 0,
            "exe_path": null, "install_dir": null, "hero_url": "", "logo_url": "",
            "cover_url": "", "icon_url": "", "is_favorite": false, "tag": ""
        }))
        .unwrap()
    }

    #[test]
    fn games_hidden_from_discord_are_left_out() {
        let games = [game("a", "Hades"), game("b", "Celeste")];
        let settings = AppSettings { discord_hidden: vec!["a".into()], ..Default::default() };
        assert!(is_hidden("Hades", &games, &settings));
        assert!(is_hidden("HADES", &games, &settings));
        assert!(!is_hidden("Celeste", &games, &settings));
        // Seen running, but not in the library: nothing says it is hidden
        assert!(!is_hidden("Tetris", &games, &settings));
        assert!(!is_hidden("Hades", &games, &AppSettings::default()));
    }
}
