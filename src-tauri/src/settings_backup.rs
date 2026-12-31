//! Settings saved to a file, to move to another PC or start over without losing
//! anything: preferences, favorites, collections, added games, play history.
//!
//! The file may be sent to someone or left in a cloud folder, so nothing secret
//! goes in it: API key, Discord webhook and Streamable account stay on this PC.

use std::collections::HashMap;
use std::fs;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::models::AppSettings;
use crate::storage::{load_settings, lock_settings, save_settings_to_disk, settings_file_path};

const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Backup {
    kuro_backup: u32,
    app_version: String,
    settings: AppSettings,
    /// Choices the window keeps for itself (design, library view).
    #[serde(default)]
    interface: HashMap<String, String>,
}

#[derive(Serialize)]
pub struct Restored {
    pub interface: HashMap<String, String>,
}

/// What belongs to this PC or this account, taken from `own`.
fn keep_own(settings: &mut AppSettings, own: &AppSettings) {
    settings.install_id = own.install_id.clone();
    // A yes given on another PC is not one for this PC.
    settings.stats_consent = own.stats_consent;
    settings.steam_api_key = own.steam_api_key.clone();
    settings.discord_webhook_url = own.discord_webhook_url.clone();
    settings.streamable_email = own.streamable_email.clone();
    settings.streamable_password = own.streamable_password.clone();
    settings.update_channel = own.update_channel.clone();
    // Community plugins run code: turning one on stays a choice made here.
    settings.enabled_user_plugins = own.enabled_user_plugins.clone();
}

fn to_file(settings: &AppSettings, version: &str, interface: HashMap<String, String>) -> Result<String, String> {
    let mut settings = settings.clone();
    keep_own(&mut settings, &AppSettings::default());
    let backup = Backup { kuro_backup: FORMAT, app_version: version.to_string(), settings, interface };
    serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())
}

fn from_file(raw: &str) -> Result<Backup, String> {
    let not_ours = || {
        crate::tr!(
            "Ce fichier n'est pas une sauvegarde de Kuro",
            "This file isn't a Kuro backup"
        )
    };
    let value: serde_json::Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).map_err(|_| not_ours())?;
    let format = value.get("kuro_backup").and_then(|v| v.as_u64()).ok_or_else(not_ours)?;
    if format > u64::from(FORMAT) {
        return Err(crate::tr!(
            "Cette sauvegarde vient d'une version plus récente de Kuro : mets Kuro à jour d'abord",
            "This backup comes from a newer Kuro: update Kuro first"
        ));
    }
    serde_json::from_value(value).map_err(|_| not_ours())
}

#[tauri::command(async)]
pub fn export_settings_backup(app: AppHandle, path: String, interface: HashMap<String, String>) -> Result<(), String> {
    let json = to_file(&load_settings(&app), &app.package_info().version.to_string(), interface)?;
    fs::write(&path, json).map_err(|e| crate::tr!("Impossible d'écrire le fichier : {e}", "Couldn't write the file: {e}"))
}

/// Replaces the settings. Kuro has to restart afterwards: shortcuts, capture
/// and themes read them once at startup.
#[tauri::command(async)]
pub fn import_settings_backup(app: AppHandle, path: String) -> Result<Restored, String> {
    let raw = fs::read_to_string(&path).map_err(|e| crate::tr!("Impossible de lire le fichier : {e}", "Couldn't read the file: {e}"))?;
    let mut backup = from_file(&raw)?;
    let _guard = lock_settings();
    let own = load_settings(&app);
    keep_own(&mut backup.settings, &own);
    // The replaced settings stay next to the new ones, in case of a mistake.
    if let Ok(current) = settings_file_path(&app) {
        if current.exists() {
            fs::copy(&current, current.with_extension("before-restore.json")).map_err(|e| e.to_string())?;
        }
    }
    save_settings_to_disk(&app, &backup.settings)?;
    Ok(Restored { interface: backup.interface })
}

#[tauri::command]
pub fn restart_app(app: AppHandle) {
    app.restart();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mine() -> AppSettings {
        AppSettings {
            install_id: "this-pc".into(),
            steam_api_key: "SECRETKEY".into(),
            discord_webhook_url: "https://discord/SECRETHOOK".into(),
            streamable_email: "SECRETMAIL".into(),
            streamable_password: "SECRETPASS".into(),
            enabled_user_plugins: vec!["SECRETPLUGIN".into()],
            favorites: vec!["steam_730".into()],
            ..Default::default()
        }
    }

    #[test]
    fn a_backup_has_no_secret_and_keeps_the_rest() {
        let json = to_file(&mine(), "2.1.0", HashMap::from([("kuro_library_view".into(), "list".into())])).unwrap();
        assert!(!json.contains("SECRET") && !json.contains("this-pc"));
        let back = from_file(&json).unwrap();
        assert_eq!(back.settings.favorites, ["steam_730"]);
        assert_eq!(back.interface["kuro_library_view"], "list");
    }

    #[test]
    fn restoring_keeps_this_pcs_accounts() {
        let mut restored = AppSettings { steam_api_key: "other".into(), ..Default::default() };
        keep_own(&mut restored, &mine());
        assert_eq!((restored.steam_api_key.as_str(), restored.install_id.as_str()), ("SECRETKEY", "this-pc"));
    }

    #[test]
    fn other_files_are_refused() {
        assert!(from_file("not json").is_err());
        assert!(from_file("{}").is_err());
        assert!(from_file(r#"{"kuro_backup": 99, "settings": {}}"#).is_err());
    }
}
