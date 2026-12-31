//! Performance settings of one game, on its page (Windows).

use std::path::Path;

use serde::Serialize;
use tauri::AppHandle;

use crate::models::GameGpu;
use crate::storage::{load_settings, lock_settings, save_settings_to_disk};

#[derive(Serialize)]
pub struct GamePerf {
    /// The boost may also change the game's own process.
    adjust_game: bool,
    /// Watches the game: its process is then never touched.
    anti_cheat: Option<String>,
    /// None without an NVIDIA card.
    gpu: Option<GameGpu>,
    /// Refresh rate of the screen, to suggest a limit just below it.
    screen_hz: Option<u32>,
    laptop: bool,
}

#[cfg(target_os = "windows")]
fn gpu_state(app: &AppHandle, game_id: &str) -> (Option<GameGpu>, Option<u32>, bool) {
    let gpu = crate::nvidia::available()
        .then(|| load_settings(app).game_gpu.get(game_id).cloned().unwrap_or_default());
    (gpu, crate::health::best_hz(), crate::health::has_battery())
}

#[cfg(not(target_os = "windows"))]
fn gpu_state(_: &AppHandle, _: &str) -> (Option<GameGpu>, Option<u32>, bool) {
    (None, None, false)
}

/// Before PLAY: the driver reads its profiles when the game starts.
#[cfg(target_os = "windows")]
pub fn apply_gpu(app: &AppHandle, game_id: &str) {
    let Some(gpu) = load_settings(app).game_gpu.get(game_id).cloned() else {
        return crate::nvidia::undo();
    };
    let Some(game) = crate::commands::get_games_cached(app).into_iter().find(|g| g.id == game_id) else { return };
    let exes = crate::nvidia::programs(game.install_dir.as_deref().map(Path::new), game.exe_path.as_deref().map(Path::new));
    let max_power = gpu.max_power && !crate::health::has_battery();
    crate::nvidia::apply(&exes, gpu.fps_limit, max_power);
}

#[tauri::command(async)]
pub fn set_game_gpu(app: AppHandle, game_id: String, gpu: GameGpu) -> Result<GameGpu, String> {
    // Below 20 the driver ignores it.
    let gpu = GameGpu { fps_limit: gpu.fps_limit.map(|v| v.clamp(20, 1000)), ..gpu };
    let _edit = lock_settings();
    let mut settings = load_settings(&app);
    if gpu == GameGpu::default() {
        settings.game_gpu.remove(&game_id);
    } else {
        settings.game_gpu.insert(game_id, gpu.clone());
    }
    save_settings_to_disk(&app, &settings)?;
    Ok(gpu)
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
    let (gpu, screen_hz, laptop) = gpu_state(&app, &game_id);
    Ok(GamePerf { adjust_game, anti_cheat, gpu, screen_hz, laptop })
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
