#[cfg(target_os = "windows")]
mod amd;
mod bench;
mod build_kind;
mod capture;
mod an_anime;
mod cartridges;
mod catalog;
mod commands;
mod diagnostics;
mod discord_rpc;
mod dlss;
mod downloads;
mod duplicate_games;
mod epic_local;
mod extra_launchers;
mod focus_log;
#[cfg(target_os = "windows")]
mod game_keys;
mod game_scan;
mod fortnite;
mod game_perf;
mod gamepad;
#[macro_use]
mod i18n;
#[cfg(target_os = "linux")]
mod heroic_local;
mod launchers_local;
mod minecraft;
mod models;
mod ocr;
mod optimizer;
mod overlay;
#[cfg(target_os = "windows")]
mod pc_scan;
mod platform;
mod reel;
mod plugins;
mod proc_scan;
mod steam_api;
mod steam_local;
mod steam_stats;
#[cfg(target_os = "windows")]
mod game_settings;
#[cfg(target_os = "windows")]
mod game_tips;
#[cfg(target_os = "windows")]
mod health;
#[cfg(target_os = "windows")]
mod known_apps;
#[cfg(target_os = "windows")]
mod laptop_power;
mod launch_follow;
mod launch_stage;
#[cfg(target_os = "windows")]
mod nvidia;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
mod ow_banner;
mod launcher_close;
#[cfg(target_os = "windows")]
mod xbox_launch;
mod roblox_games;
mod screen_probe;
mod steam_accounts;
#[cfg(target_os = "windows")]
mod system_sound;
mod protect;
mod settings_backup;
mod storage;
mod telemetry;
mod thumbs;
mod time_to_beat;
mod tray;
mod updates;
mod user_plugins;
mod native_plugins;
mod wine_runners;
mod valorant;
mod vdf;
mod voice;
mod watcher;
mod webview_mem;
mod window_focus;
#[cfg(target_os = "windows")]
mod windows_native;

use commands::{
    add_custom_game, add_timeline_bookmark, apply_boost_preset, apply_windows_gaming_baseline,
    capture_clip_frame, check_for_update, clean_shader_and_temp_cache, compress_for_discord, create_reel,
    copy_capture_to_clipboard, delete_capture, download_and_install_update, open_release_page, get_boost_status, get_clip_waveform,
    get_discord_rpc_status, get_epic_path, get_launcher_diagnostics, export_launcher_diagnostics, get_game_achievements, get_game_details, get_games,
    get_hd_backdrop, get_latest_overlay_toast, get_playtime_analytics, get_replay_status,
    debug_log, get_debug_log_path, get_platform_info, install_ffmpeg, repair_capture, update_dev_theme, get_gamepad_status, get_gamepad_kind, get_plugins, get_running_games, get_settings, get_steam_path, get_steam_social, get_uninstalled_steam_games, install_cs2_gsi,
    install_dota2_gsi, install_steam_game, launch_game, list_audio_devices, list_captures, open_app_data_folder,
    open_captures_folder, open_game_folder, remove_custom_game, rename_capture,
    reset_custom_heroes, restore_boost, run_manual_boost, save_replay_clip, save_settings,
    send_capture_to_discord_webhook, set_custom_hero, set_plugin_enabled, update_gamepad_settings, set_game_boost_config, share_clip_link,
    start_replay_buffer, stop_game, stop_replay_buffer, take_screenshot,
    test_overlay_notification, toggle_favorite, toggle_pin_capture, trim_clip, uninstall_app,
    update_boost_settings, update_capture_settings, update_discord_settings, update_preferences,
    update_profile_customization,
};
use tauri_plugin_global_shortcut::ShortcutState;

/// Kuro opens smaller on a screen its usual size doesn't fit (a laptop with
/// large text, for example): its edges, and its close button, would be outside.
fn fit_screen(app: &tauri::AppHandle) {
    let Some(window) = tauri::Manager::get_webview_window(app, "main") else { return };
    let Ok(Some(monitor)) = window.current_monitor() else { return };
    let Ok(size) = window.outer_size() else { return };
    let area = monitor.work_area().size;
    let Some((width, height)) = fitted((size.width, size.height), (area.width, area.height)) else { return };
    let scale = monitor.scale_factor();
    let least = |full: f64, now: u32| full.min(f64::from(now) / scale);
    let _ = window.set_min_size(Some(tauri::LogicalSize::new(least(1080.0, width), least(680.0, height))));
    let _ = window.set_size(tauri::PhysicalSize::new(width, height));
    let _ = window.center();
}

/// The size to take when `size` is larger than `area`.
fn fitted(size: (u32, u32), area: (u32, u32)) -> Option<(u32, u32)> {
    let known = area.0 > 0 && area.1 > 0;
    (known && (size.0 > area.0 || size.1 > area.1)).then(|| (size.0.min(area.0), size.1.min(area.1)))
}

#[cfg(test)]
mod fit_tests {
    #[test]
    fn only_a_window_too_large_changes() {
        assert_eq!(super::fitted((1360, 820), (1920, 1040)), None);
        assert_eq!(super::fitted((1360, 820), (1280, 680)), Some((1280, 680)));
        assert_eq!(super::fitted((1360, 820), (1440, 790)), Some((1360, 790)));
        assert_eq!(super::fitted((1360, 820), (0, 0)), None);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        // One Kuro at a time: two would record into the same replay buffer
        // (mixed-up clips, auto-clips counted twice, twice the FPS cost).
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_main(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        capture::handle_global_shortcut(app, shortcut);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle().clone();
            fit_screen(&handle);
            let settings = storage::load_settings(&handle);
            i18n::set_language(&settings.language);
            optimizer::recover_after_crash(&handle);
            #[cfg(target_os = "windows")]
            if let Ok(dir) = tauri::Manager::path(&handle).app_config_dir() {
                // Loading the driver's profiles takes a moment.
                std::thread::spawn(move || {
                    laptop_power::recover(dir.join("laptop_power_undo.json"));
                    nvidia::recover(dir.join("nvidia_undo.json"));
                    amd::recover(dir.join("amd_undo.json"));
                });
            }
            let _ = capture::sync_global_shortcuts(&handle, &settings.capture);
            gamepad::apply_settings(settings.gamepad_enabled, settings.gamepad_home_shortcut);
            gamepad::start_gamepad_thread(handle.clone());
            focus_log::start();
            telemetry::start(&handle);
            if let Err(e) = tray::init(&handle) {
                eprintln!("tray icon unavailable: {e}");
            }
            // The watcher starts the replay with a game; here only for those who
            // want it on the desktop too.
            if settings.capture.clips_enabled && settings.capture.record_without_game {
                let bg = handle.clone();
                std::thread::spawn(move || {
                    let _ = capture::start_replay_buffer(&bg);
                });
            }
            let rpc_enabled = settings.discord_rpc_enabled;
            std::thread::spawn(move || {
                discord_rpc::sync_discord_presence(rpc_enabled, discord_rpc::DEFAULT_DISCORD_CLIENT_ID, None);
            });
            std::thread::spawn(optimizer::repair_gpu_preferences_once);
            tauri::async_runtime::spawn(commands::backfill_custom_game_metadata(handle.clone()));
            {
                let h = handle.clone();
                tauri::async_runtime::spawn(async move {
                    if launchers_local::prefetch_hoyo_art().await {
                        let _ = tauri::Emitter::emit(&h, "library-changed", ());
                    }
                });
            }
            {
                // Games outside the launchers, found in the background after startup.
                let h = handle.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(8));
                    platform::lower_current_thread_priority();
                    let found = commands::scan_pc_games_now(&h);
                    let _ = tauri::Emitter::emit(&h, "pc-games-found", found.len());
                });
            }
            let rt_app = handle.clone();
            optimizer::start_realtime_boost_daemon(rt_app);
            watcher::start_background_watcher(handle.clone());
            voice::apply(&handle, settings.capture.voice_commands);
            {
                let h = handle.clone();
                std::thread::spawn(move || watcher::ensure_cs2_gsi(&h));
            }
            Ok(())
        })
        .manage(updates::PendingUpdate::default())
        .on_window_event(|window, event| {
            use tauri::Manager;
            // Closing the window hides it: Kuro keeps running in the tray.
            // Back in front: the web view gets its full memory back.
            if let tauri::WindowEvent::Focused(true) = event {
                if window.label() == "main" {
                    webview_mem::set_low_memory(window.app_handle(), false);
                }
            }
            // Minimized: nobody sees the interface, it gives its memory back.
            if let tauri::WindowEvent::Resized(_) = event {
                if window.label() == "main" && window.is_minimized().unwrap_or(false) {
                    webview_mem::set_low_memory(window.app_handle(), true);
                }
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" && storage::load_settings(window.app_handle()).close_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                    // Hidden in the tray: same, until it's opened again.
                    webview_mem::set_low_memory(window.app_handle(), true);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            updates::check_update,
            updates::install_update,
            thumbs::clip_thumbnail,
            thumbs::save_recap_image,
            settings_backup::export_settings_backup,
            settings_backup::import_settings_backup,
            settings_backup::restart_app,
            get_steam_path,
            get_epic_path,
            get_launcher_diagnostics,
            export_launcher_diagnostics,
            get_games,
            get_playtime_analytics,
            launch_game,
            get_running_games,
            stop_game,
            commands::focus_game,
            commands::leave_launch_screen,
            get_settings,
            save_settings,
            get_plugins,
            set_plugin_enabled,
            user_plugins::list_user_plugins,
            user_plugins::set_user_plugin_enabled,
            user_plugins::read_user_plugin,
            user_plugins::open_user_plugins_folder,
            native_plugins::native_plugin_call,
            native_plugins::native_plugin_stop,
            native_plugins::build_native_plugin,
            commands::list_wine_runners,
            commands::set_wine_runner,
            get_gamepad_status,
            get_gamepad_kind,
            update_gamepad_settings,
            update_preferences,
            commands::set_stats_consent,
            commands::set_time_to_beat,
            update_profile_customization,
            update_discord_settings,
            get_discord_rpc_status,
            send_capture_to_discord_webhook,
            get_boost_status,
            #[cfg(target_os = "windows")]
            health::get_gaming_health,
            #[cfg(target_os = "windows")]
            health::open_health_page,
            #[cfg(target_os = "windows")]
            health::fix_gaming_health,
            #[cfg(target_os = "windows")]
            pc_scan::scan_apps,
            #[cfg(target_os = "windows")]
            pc_scan::close_apps,
            #[cfg(target_os = "windows")]
            pc_scan::reopen_apps,
            #[cfg(target_os = "windows")]
            pc_scan::set_startup_app,
            #[cfg(target_os = "windows")]
            pc_scan::open_startup_page,
            #[cfg(target_os = "windows")]
            pc_scan::set_close_before_game,
            #[cfg(target_os = "windows")]
            laptop_power::get_laptop_power,
            #[cfg(target_os = "windows")]
            laptop_power::set_laptop_power,
            #[cfg(target_os = "windows")]
            game_tips::get_game_tips,
            #[cfg(target_os = "windows")]
            game_tips::apply_game_tips,
            #[cfg(target_os = "windows")]
            game_tips::undo_game_tips,
            #[cfg(target_os = "windows")]
            game_tips::get_all_game_tips,
            game_perf::get_game_perf,
            game_perf::set_game_adjust,
            game_perf::set_game_gpu,
            update_boost_settings,
            apply_boost_preset,
            set_game_boost_config,
            apply_windows_gaming_baseline,
            run_manual_boost,
            restore_boost,
            clean_shader_and_temp_cache,
            get_game_achievements,
            update_capture_settings,
            toggle_favorite,
            add_custom_game,
            remove_custom_game,
            get_steam_social,
            get_hd_backdrop,
            get_game_details,
            time_to_beat::get_time_to_beat,
            set_custom_hero,
            open_game_folder,
            open_app_data_folder,
            uninstall_app,
            reset_custom_heroes,
            install_cs2_gsi,
            install_dota2_gsi,
            list_audio_devices,
            get_platform_info,
            install_ffmpeg,
            repair_capture,
            commands::test_capture,
            update_dev_theme,
            debug_log,
            get_debug_log_path,
            get_replay_status,
            start_replay_buffer,
            stop_replay_buffer,
            save_replay_clip,
            trim_clip,
            compress_for_discord,
            create_reel,
            share_clip_link,
            get_clip_waveform,
            capture_clip_frame,
            rename_capture,
            add_timeline_bookmark,
            get_latest_overlay_toast,
            test_overlay_notification,
            copy_capture_to_clipboard,
            toggle_pin_capture,
            take_screenshot,
            list_captures,
            delete_capture,
            open_captures_folder,
            check_for_update,
            download_and_install_update,
            open_release_page,
            i18n::set_ui_language,
            commands::get_achievement_overview,
            commands::save_collections,
            commands::set_streamable_account,
            commands::get_pc_games,
            commands::set_custom_cover,
            commands::set_custom_logo,
            build_kind::build_kind,
            commands::search_roblox_experiences,
            commands::add_roblox_experience,
            commands::remove_roblox_experience,
            commands::steamgriddb_get,
            tray::set_tray_recent,
            commands::set_home_visibility,
            commands::set_discord_visibility,
            commands::get_gpu_dlss_status,
            commands::get_downloads,
            commands::get_catalog_home,
            commands::browse_catalog,
            commands::search_catalog,
            commands::open_store_uri,
            commands::get_steam_libraries,
            commands::start_steam_download,
            commands::resume_steam_download,
            commands::open_store_downloads,
            commands::get_game_dlss_info,
            commands::install_dlss5,
            commands::uninstall_dlss5,
            commands::get_game_install_info,
            commands::get_protondb_summary,
            commands::open_link,
            commands::get_steam_accounts,
            commands::run_fps_benchmark,
            commands::switch_steam_account,
            get_uninstalled_steam_games,
            install_steam_game,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|_app_handle, event| {
        if let tauri::RunEvent::Exit = event {
            capture::stop_replay_buffer_process();
            discord_rpc::disconnect_discord_rpc();
            native_plugins::kill_all();
            let _ = optimizer::restore_after_game();
            // Kept by the laptop and by AMD for every game: not left behind.
            #[cfg(target_os = "windows")]
            {
                laptop_power::stop();
                amd::undo();
            }
        }
    });
}
