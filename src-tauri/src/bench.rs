//! FPS benchmark: boost off vs boost on, measured by Intel PresentMon.
//!
//! PresentMon reads Windows' ETW present events, which needs administrator
//! rights: Windows asks once, for PresentMon itself, which records the whole
//! test. Kuro turns the boost on halfway and compares the two halves.

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

const PRESENTMON_URL: &str =
    "https://github.com/GameTechDev/PresentMon/releases/download/v2.6.1/PresentMon-2.6.1-x64.exe";
/// SHA-256 of the file above (Intel-signed): anything else is refused.
const PRESENTMON_SHA256: &str = "809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a";

/// Seconds before the first half: time to go back into the game.
pub const BENCH_COUNTDOWN_SECS: u64 = 10;
/// Left out after the boost is turned on: time for it to take effect.
const SETTLE_SECS: u64 = 3;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FpsStats {
    pub app: String,
    pub frames: usize,
    pub avg_fps: f64,
    /// FPS of the slowest 1% of frames (99th percentile frame time).
    pub low_1pct_fps: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BenchResult {
    pub boost_off: FpsStats,
    pub boost_on: FpsStats,
    /// (on - off) / off, in %.
    pub avg_gain_pct: f64,
    pub low_gain_pct: f64,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Downloads PresentMon once into Kuro's data folder and checks its hash.
async fn ensure_presentmon(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("tools");
    let exe = dir.join("PresentMon-2.6.1-x64.exe");
    if let Ok(bytes) = fs::read(&exe) {
        if sha256_hex(&bytes) == PRESENTMON_SHA256 {
            return Ok(exe);
        }
        let _ = fs::remove_file(&exe);
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let bytes = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?
        .get(PRESENTMON_URL)
        .send()
        .await
        .map_err(|e| crate::tr!("Téléchargement de PresentMon impossible : {e}", "Couldn't download PresentMon: {e}"))?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    if sha256_hex(&bytes) != PRESENTMON_SHA256 {
        return Err(crate::tr!(
            "Le fichier PresentMon téléchargé ne correspond pas à la version attendue : annulé.",
            "The downloaded PresentMon file doesn't match the expected version: cancelled."
        ));
    }
    fs::write(&exe, &bytes).map_err(|e| e.to_string())?;
    Ok(exe)
}

/// When (seconds since the recording started) and how long, for each frame of
/// the game: the process with the most frames in a PresentMon CSV, ignoring the
/// compositor and Kuro itself.
fn game_frames(raw: &str) -> Option<(String, Vec<(f64, f64)>)> {
    let mut lines = raw.lines();
    let header: Vec<&str> = lines.next()?.split(',').map(str::trim).collect();
    let col = |names: &[&str]| header.iter().position(|h| names.iter().any(|n| h.eq_ignore_ascii_case(n)));
    let app_col = col(&["Application", "ProcessName"])?;
    let time_col = col(&["TimeInSeconds"])?;
    let ms_col = col(&["MsBetweenPresents", "FrameTime", "MsBetweenAppStart"])?;
    let mut per_app: HashMap<String, Vec<(f64, f64)>> = HashMap::new();
    for line in lines {
        let cells: Vec<&str> = line.split(',').collect();
        let (Some(app), Some(at), Some(ms)) = (cells.get(app_col), cells.get(time_col), cells.get(ms_col)) else { continue };
        let app = app.trim().to_string();
        let lower = app.to_ascii_lowercase();
        if lower == "dwm.exe" || lower.starts_with("kuro") || lower.contains("msedgewebview2") {
            continue;
        }
        if let (Ok(at), Ok(ms)) = (at.trim().parse::<f64>(), ms.trim().parse::<f64>()) {
            if ms > 0.05 && ms < 1000.0 {
                per_app.entry(app).or_default().push((at, ms));
            }
        }
    }
    per_app.into_iter().max_by_key(|(_, v)| v.len())
}

/// FPS over the frames shown between `from` and `to` (seconds).
fn stats_between(app: &str, frames: &[(f64, f64)], from: f64, to: f64) -> Option<FpsStats> {
    let mut times: Vec<f64> = frames.iter().filter(|(at, _)| *at >= from && *at < to).map(|(_, ms)| *ms).collect();
    if times.len() < 30 {
        return None;
    }
    let mean = times.iter().sum::<f64>() / times.len() as f64;
    times.sort_by(|a, b| a.total_cmp(b));
    let p99 = times[((times.len() as f64 * 0.99) as usize).min(times.len() - 1)];
    Some(FpsStats {
        app: app.to_string(),
        frames: times.len(),
        avg_fps: 1000.0 / mean,
        low_1pct_fps: 1000.0 / p99,
    })
}

fn gain(off: f64, on: f64) -> f64 {
    if off <= 0.0 {
        0.0
    } else {
        ((on - off) / off * 1000.0).round() / 10.0
    }
}

/// Runs the A/B test on whatever game is in the foreground.
#[cfg(target_os = "windows")]
pub async fn run(app: AppHandle, secs: u64) -> Result<BenchResult, String> {
    let secs = secs.clamp(10, 120);
    let pm = ensure_presentmon(&app).await?;
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("bench")
        .join(format!("{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let csv = dir.join("frames.csv");
    // One recording for both halves, cut afterwards by the time of each frame.
    // A little longer than needed: turning the boost on takes a moment.
    let args = format!(
        "--output_file \"{}\" --timed {} --terminate_after_timed --stop_existing_session --no_console_stats --v1_metrics --session_name KuroBench",
        csv.display(),
        BENCH_COUNTDOWN_SECS + 2 * secs + SETTLE_SECS + 8,
    );

    // Boost off for the first half: nothing may re-boost the game meanwhile.
    crate::optimizer::set_bench_hold(true);
    let _ = crate::optimizer::restore_after_game();

    let settings = crate::storage::load_settings(&app);
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<BenchResult, String> {
        // Windows asks for administrator rights, for PresentMon itself.
        let recording = crate::windows_native::shell_run(&pm.to_string_lossy(), &args, None, true).map_err(|_| {
            crate::tr!(
                "Mesure annulée : les droits administrateur sont nécessaires pour lire les FPS.",
                "Measurement cancelled: administrator rights are needed to read FPS."
            )
        })?;
        let no_answer = || crate::tr!("PresentMon n'a pas répondu", "PresentMon didn't respond");
        let recording = recording.ok_or_else(no_answer)?;
        let started = Instant::now();
        let off_from = BENCH_COUNTDOWN_SECS as f64;
        let off_to = off_from + secs as f64;
        if recording.wait(Duration::from_secs(BENCH_COUNTDOWN_SECS + secs + 1)) {
            return Err(no_answer());
        }
        // Boost on for the second half.
        crate::optimizer::set_bench_hold(false);
        let _ = crate::optimizer::activate_boost_for_launch(&settings.boost, "Benchmark", None);
        let on_from = started.elapsed().as_secs_f64() + SETTLE_SECS as f64;
        let on_to = on_from + secs as f64;
        if !recording.wait(Duration::from_secs(secs + 60)) {
            return Err(no_answer());
        }
        let raw = fs::read_to_string(&csv).map_err(|_| no_answer())?;
        let measured = game_frames(&raw).and_then(|(app, frames)| {
            Some((stats_between(&app, &frames, off_from, off_to)?, stats_between(&app, &frames, on_from, on_to)?))
        });
        let Some((off, on)) = measured else {
            return Err(crate::tr!(
                "Aucune image mesurée : le jeu était-il au premier plan ?",
                "No frames measured: was the game in the foreground?"
            ));
        };
        Ok(BenchResult {
            avg_gain_pct: gain(off.avg_fps, on.avg_fps),
            low_gain_pct: gain(off.low_1pct_fps, on.low_1pct_fps),
            boost_off: off,
            boost_on: on,
        })
    })
    .await
    .map_err(|e| e.to_string())
    .and_then(|r| r);
    crate::optimizer::set_bench_hold(false);
    let _ = fs::remove_dir_all(&dir);
    result
}

#[cfg(not(target_os = "windows"))]
pub async fn run(_app: AppHandle, _secs: u64) -> Result<BenchResult, String> {
    Err(crate::tr!("Le test FPS est disponible sur Windows", "The FPS test is available on Windows"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_picks_the_game_and_splits_the_halves() {
        let mut csv = String::from("Application,ProcessID,TimeInSeconds,MsBetweenPresents\n");
        for i in 0..400 {
            // First 200 frames (0-2 s): 99 at 10 ms and 1 at 40 ms, per 100. Then 5 ms.
            let ms = if i >= 200 { 5.0 } else if i % 100 == 0 { 40.0 } else { 10.0 };
            csv.push_str(&format!("game.exe,1,{},{ms}\n", i as f64 / 100.0));
        }
        for i in 0..900 {
            csv.push_str(&format!("dwm.exe,2,{i},16.6\n"));
        }
        let (app, frames) = game_frames(&csv).unwrap();
        assert_eq!(app, "game.exe");
        let off = stats_between(&app, &frames, 0.0, 2.0).unwrap();
        assert_eq!(off.frames, 200);
        assert!((off.avg_fps - 1000.0 / 10.3).abs() < 0.5);
        assert!((off.low_1pct_fps - 25.0).abs() < 0.01);
        let on = stats_between(&app, &frames, 2.0, 4.0).unwrap();
        assert_eq!((on.frames, on.avg_fps), (200, 200.0));
        assert_eq!(gain(100.0, 104.0), 4.0);
    }

    #[test]
    fn too_few_frames_is_no_result() {
        let (app, frames) = game_frames("Application,TimeInSeconds,MsBetweenPresents\ngame.exe,1,10\n").unwrap();
        assert!(stats_between(&app, &frames, 0.0, 5.0).is_none());
    }
}
