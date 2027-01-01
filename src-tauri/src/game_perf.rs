//! Performance settings of one game, on its page (Windows).

use std::path::Path;

use serde::Serialize;
use tauri::AppHandle;

use crate::dlss::GameDlssInfo;
use crate::models::{Game, GameGpu};
use crate::storage::{load_settings, lock_settings, save_settings_to_disk};

#[derive(Serialize)]
pub struct GamePerf {
    /// The boost may also change the game's own process.
    adjust_game: bool,
    /// Watches the game: its process is then never touched.
    anti_cheat: Option<String>,
    /// None without an NVIDIA or AMD card.
    gpu: Option<CardPerf>,
    /// Refresh rate of the screen, to suggest a limit just below it.
    screen_hz: Option<u32>,
}

/// Whether a setting of the driver suits this game.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub enum Offer {
    Yes,
    /// The driver is too old for it.
    OldDriver,
    /// The game has its own, which does it better.
    InGame,
    AntiCheat,
}

#[derive(Serialize)]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub struct CardPerf {
    brand: &'static str,
    chosen: GameGpu,
    limit: bool,
    max_power: bool,
    /// None when the card can't.
    made_frames: Option<Offer>,
    newest_dlss: Option<Offer>,
}

/// Generated frames (Smooth Motion, turned on in the NVIDIA app) and the newest
/// DLSS, on an NVIDIA card.
#[cfg(target_os = "windows")]
fn nvidia_offers(series: Option<u32>, driver: Option<(u32, u32)>, game: &GameDlssInfo) -> (Option<Offer>, Option<Offer>) {
    /// First driver able to replace a game's DLSS.
    const DLSS_DRIVER: (u32, u32) = (572, 16);
    let watched = game.anti_cheat.is_some();
    let frames = series.filter(|s| *s >= 40).map(|_| match () {
        _ if watched => Offer::AntiCheat,
        _ if game.has_frame_gen => Offer::InGame,
        _ if crate::nvidia::has_smooth_motion(series, driver) => Offer::Yes,
        _ => Offer::OldDriver,
    });
    let dlss = series.filter(|s| *s >= 20 && game.has_dlss).map(|_| match () {
        _ if watched => Offer::AntiCheat,
        _ if driver.is_some_and(|d| d >= DLSS_DRIVER) => Offer::Yes,
        _ => Offer::OldDriver,
    });
    (frames, dlss)
}

#[cfg(target_os = "windows")]
fn card_perf(app: &AppHandle, game_id: &str, game: &GameDlssInfo) -> Option<CardPerf> {
    let chosen = load_settings(app).game_gpu.get(game_id).cloned().unwrap_or_default();
    if crate::nvidia::available() {
        let card = crate::health::main_gpu();
        let series = card.as_ref().and_then(|g| crate::dlss::rtx_series(&g.name));
        let (made_frames, newest_dlss) = nvidia_offers(series, card.and_then(|g| g.nvidia_driver), game);
        let max_power = !crate::health::has_battery();
        return Some(CardPerf { brand: "nvidia", chosen, limit: true, max_power, made_frames, newest_dlss });
    }
    let radeon = crate::amd::abilities().filter(|a| a.limit || a.frames)?;
    let made_frames = radeon.frames.then_some(if game.anti_cheat.is_some() { Offer::AntiCheat } else { Offer::Yes });
    Some(CardPerf { brand: "amd", chosen, limit: radeon.limit, max_power: false, made_frames, newest_dlss: None })
}

#[cfg(target_os = "windows")]
fn gpu_state(app: &AppHandle, game_id: &str, game: &GameDlssInfo) -> (Option<CardPerf>, Option<u32>) {
    (card_perf(app, game_id, game), crate::health::best_hz())
}

#[cfg(not(target_os = "windows"))]
fn gpu_state(_: &AppHandle, _: &str, _: &GameDlssInfo) -> (Option<CardPerf>, Option<u32>) {
    (None, None)
}

/// Before PLAY: the driver reads its profiles when the game starts.
#[cfg(target_os = "windows")]
pub fn apply_gpu(app: &AppHandle, game_id: &str) {
    let Some(gpu) = load_settings(app).game_gpu.get(game_id).cloned() else {
        crate::amd::undo();
        return crate::nvidia::undo();
    };
    let Some(game) = crate::commands::get_games_cached(app).into_iter().find(|g| g.id == game_id) else { return };
    let exes = crate::nvidia::programs(game.install_dir.as_deref().map(Path::new), game.exe_path.as_deref().map(Path::new));
    // Looked up again: an update may have brought an anti-cheat to the game.
    let (mut frames, mut dlss) = (false, false);
    if gpu.made_frames || gpu.newest_dlss {
        if let Some(card) = game_info(&game).ok().and_then(|info| card_perf(app, game_id, &info)) {
            frames = gpu.made_frames && card.made_frames == Some(Offer::Yes);
            dlss = gpu.newest_dlss && card.newest_dlss == Some(Offer::Yes);
        }
    }
    let accepted = if crate::nvidia::available() {
        crate::nvidia::apply(&exes, wanted(&gpu, dlss))
    } else {
        crate::amd::apply(gpu.fps_limit, frames)
    };
    if !accepted && !exes.is_empty() {
        crate::capture::record_engine_event(crate::tr!(
            "Le pilote graphique a refusé un réglage de {}", "The graphics driver refused a setting of {}", game.name
        ));
    }
}

#[cfg(target_os = "windows")]
fn wanted(gpu: &GameGpu, dlss: bool) -> crate::nvidia::Wanted {
    let series = || crate::health::main_gpu().and_then(|g| crate::dlss::rtx_series(&g.name));
    crate::nvidia::Wanted {
        fps: gpu.fps_limit,
        max_power: gpu.max_power && !crate::health::has_battery(),
        dlss_for: dlss.then(series).flatten(),
    }
}

/// Said when the player turns it on, rather than during the game.
#[cfg(target_os = "windows")]
fn driver_accepts(gpu: &GameGpu) -> bool {
    !gpu.newest_dlss || !crate::nvidia::available() || crate::nvidia::accepts(wanted(gpu, true))
}

#[cfg(not(target_os = "windows"))]
fn driver_accepts(_: &GameGpu) -> bool {
    true
}

#[tauri::command(async)]
pub fn set_game_gpu(app: AppHandle, game_id: String, gpu: GameGpu) -> Result<GameGpu, String> {
    // Below 20 the driver ignores it.
    let gpu = GameGpu { fps_limit: gpu.fps_limit.map(|v| v.clamp(20, 1000)), ..gpu };
    if !driver_accepts(&gpu) {
        return Err(crate::tr!(
            "Le pilote NVIDIA refuse ce réglage. Mettez-le à jour, puis réessayez.",
            "The NVIDIA driver refuses this setting. Update it, then try again."
        ));
    }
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

fn find_game(app: &AppHandle, game_id: &str) -> Result<Game, String> {
    crate::commands::get_games_cached(app)
        .into_iter()
        .find(|g| g.id == game_id)
        .ok_or_else(|| crate::tr!("Jeu introuvable", "Game not found"))
}

/// What the game's folder tells: its DLSS, its anti-cheat.
fn game_info(game: &Game) -> Result<GameDlssInfo, String> {
    let exe = game.exe_path.as_deref().map(Path::new);
    let Some(dir) = game.install_dir.as_deref().map(Path::new).or(exe.and_then(Path::parent)) else {
        return Err(crate::tr!("Dossier du jeu introuvable", "Game folder not found"));
    };
    Ok(crate::dlss::game_info_for(dir, exe, &game.source, game.appid.as_deref()))
}

#[tauri::command(async)]
pub fn get_game_perf(app: AppHandle, game_id: String) -> Result<GamePerf, String> {
    let info = game_info(&find_game(&app, &game_id)?)?;
    let (gpu, screen_hz) = gpu_state(&app, &game_id, &info);
    let anti_cheat = info.anti_cheat;
    let adjust_game = anti_cheat.is_none() && load_settings(&app).adjusted_games.contains(&game_id);
    Ok(GamePerf { adjust_game, anti_cheat, gpu, screen_hz })
}

#[tauri::command(async)]
pub fn set_game_adjust(app: AppHandle, game_id: String, on: bool) -> Result<(), String> {
    if on {
        if let Some(name) = game_info(&find_game(&app, &game_id)?)?.anti_cheat {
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

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    fn what_each_game_is_offered() {
        let driver = Some((621, 24));
        let game = |has_dlss, has_frame_gen, anti_cheat: Option<&str>| GameDlssInfo {
            has_dlss,
            has_frame_gen,
            anti_cheat: anti_cheat.map(str::to_string),
            ..Default::default()
        };
        assert_eq!(nvidia_offers(Some(40), driver, &game(true, false, None)), (Some(Offer::Yes), Some(Offer::Yes)));
        // Its own frame generation is better: never both.
        assert_eq!(nvidia_offers(Some(50), driver, &game(true, true, None)).0, Some(Offer::InGame));
        let watched = nvidia_offers(Some(40), driver, &game(true, false, Some("Easy Anti-Cheat")));
        assert_eq!(watched, (Some(Offer::AntiCheat), Some(Offer::AntiCheat)));
        assert_eq!(nvidia_offers(Some(40), Some((566, 36)), &game(true, false, None)), (Some(Offer::OldDriver), Some(Offer::OldDriver)));
        // RTX 30: no Smooth Motion. No DLSS in the game: nothing to replace.
        assert_eq!(nvidia_offers(Some(30), driver, &game(true, false, None)), (None, Some(Offer::Yes)));
        assert_eq!(nvidia_offers(Some(40), driver, &game(false, false, None)), (Some(Offer::Yes), None));
        assert_eq!(nvidia_offers(None, driver, &game(true, false, None)), (None, None));
    }
}
