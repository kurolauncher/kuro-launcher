//! How long a game takes to finish, for its page. The times come from IGDB
//! through Kuro's own server (stats-worker/src/times.js), because IGDB wants a
//! secret that can't ship in the app. Only the game is sent, never the install
//! id, and nothing at all when the anonymous usage stats are off.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

const ENDPOINT: &str = "https://stats.kurolauncher.xyz/v1/times";

/// Minutes to finish, None where IGDB has no value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameTimes {
    pub story: Option<u32>,
    pub extras: Option<u32>,
    pub complete: Option<u32>,
}

/// Answers of this session, "no times" included.
static CACHE: Mutex<Option<HashMap<String, Option<GameTimes>>>> = Mutex::new(None);

/// The question for one game: its Steam id, else its title.
fn query(source: &str, appid: &str, name: &str) -> Option<(&'static str, String)> {
    let appid = appid.trim();
    if source == "steam" && !appid.is_empty() && appid.chars().all(|c| c.is_ascii_digit()) {
        return Some(("steam", appid.to_string()));
    }
    let name = name.trim();
    (!name.is_empty() && name.chars().count() <= 120).then(|| ("name", name.to_string()))
}

fn parse(body: &str) -> Option<GameTimes> {
    let times: GameTimes = serde_json::from_str(body).ok()?;
    (times.story.is_some() || times.extras.is_some() || times.complete.is_some()).then_some(times)
}

#[tauri::command]
pub async fn get_time_to_beat(app: AppHandle, source: String, appid: String, name: String) -> Option<GameTimes> {
    if !crate::storage::load_settings(&app).time_to_beat_allowed() {
        return None;
    }
    let (key, value) = query(&source, &appid, &name)?;
    let id = format!("{key}:{value}");
    if let Some(hit) = CACHE.lock().ok().and_then(|c| c.as_ref()?.get(&id).cloned()) {
        return hit;
    }
    let client = reqwest::Client::builder().timeout(Duration::from_secs(8)).user_agent("Kuro").build().ok()?;
    let resp = client.get(ENDPOINT).query(&[(key, value)]).send().await.ok()?;
    // Not remembered: the server may only be busy.
    if !resp.status().is_success() {
        return None;
    }
    let times = parse(&resp.text().await.ok()?);
    if let Ok(mut c) = CACHE.lock() {
        c.get_or_insert_with(HashMap::new).insert(id, times.clone());
    }
    times
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_by_steam_id_else_by_title() {
        assert_eq!(query("steam", "292030", "The Witcher 3"), Some(("steam", "292030".into())));
        assert_eq!(query("epic", "ns:item:app", "Celeste"), Some(("name", "Celeste".into())));
        assert_eq!(query("local", "", "  "), None);
    }

    #[test]
    fn answers_without_times_count_as_none() {
        assert_eq!(parse(r#"{"story":null,"extras":null,"complete":null,"count":0}"#), None);
        assert_eq!(parse("Kuro stats"), None);
        let t = parse(r#"{"story":600,"extras":null,"complete":1500,"count":12}"#).unwrap();
        assert_eq!((t.story, t.extras, t.complete), (Some(600), None, Some(1500)));
    }
}
