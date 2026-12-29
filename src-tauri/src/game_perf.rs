//! Performance settings of one game, on its page (Windows).

use std::path::Path;

use serde::Serialize;
use tauri::AppHandle;

use crate::storage::{load_settings, lock_settings, save_settings_to_disk};

#[derive(Serialize)]
pub struct GamePerf {
    /// The boost may also change the game's own process.
    adjust_game: bool,
    /// Watches the game: its process is then never touched.
    anti_cheat: Option<String>,
}

fn anti_cheat(app: &AppHandle, game_id: &str) -> Result<Option<String>, String> {
    let game = crate::commands::get_games_cached(app)
        .into_iter()
        .find(|g| g.id == game_id)
        .ok_or_else(|| crate::tr!("Jeu introuvable", "Game not found"))?;
    let exe = game.exe_path.as_deref().map(Path::new);
    let Some(dir) = game.install_dir.as_deref().map(Path::new).or(exe.and_then(Path::parent)) else {
        return Err(crate::tr!("Dossier du jeu introuvable", "Game folder not found"));
    };
    Ok(crate::dlss::game_info_for(dir, exe, &game.source, game.appid.as_deref()).anti_cheat)
}

#[tauri::command(async)]
pub fn get_game_perf(app: AppHandle, game_id: String) -> Result<GamePerf, String> {
    let anti_cheat = anti_cheat(&app, &game_id)?;
    let adjust_game = anti_cheat.is_none() && load_settings(&app).adjusted_games.contains(&game_id);
    Ok(GamePerf { adjust_game, anti_cheat })
}

#[tauri::command(async)]
pub fn set_game_adjust(app: AppHandle, game_id: String, on: bool) -> Result<(), String> {
    if on {
        if let Some(name) = anti_cheat(&app, &game_id)? {
            return Err(crate::tr!("Refusé : {name} surveille ce jeu.", "Refused: {name} watches this game."));
        }
    }
    let _edit = lock_settings();
    let mut settings = load_settings(&app);
    if on {
        settings.adjusted_games.insert(game_id);
    } else {
        settings.adjusted_games.remove(&game_id);
    }
    save_settings_to_disk(&app, &settings)
}
