//! Kuro Reel: a vertical video of a session's best moments, cut around each
//! kill and on the beat of the player's music. All on this PC, with ffmpeg.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter};

use crate::capture;
use crate::models::{CaptureItem, ClipMarker};
use crate::storage::load_settings;

pub const REEL_LABEL: &str = "Kuro Reel";
/// Longest reel: a short that is watched to the end.
const MAX_SECS: f64 = 30.0;
/// Below this, the cuts start earlier to give the video some body.
const COMFORT_SECS: f64 = 12.0;
/// Kills closer than this belong to the same fight, kept or left as a whole.
const FIGHT_GAP: f64 = 15.0;
const PRE_ROLL: f64 = 2.4;
const POST_ROLL: f64 = 1.1;
/// Clips recorded within this time of the newest one: the same session.
const SESSION_SECS: f64 = 6.0 * 3600.0;

static BUSY: AtomicBool = AtomicBool::new(false);

/// One clip a reel may draw from.
#[derive(Clone, Debug)]
struct Source {
    path: PathBuf,
    secs: f64,
    /// Unix time of its first picture.
    from: f64,
    /// Seconds into the clip where something happens.
    moments: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
struct Cut {
    source: usize,
    start: f64,
    end: f64,
    /// Seconds into the clip of the kills shown.
    moments: Vec<f64>,
}

/// The beat of a piece of music, from `start` seconds into the file.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Beat {
    start: f64,
    period: f64,
}

fn total(cuts: &[Cut]) -> f64 {
    cuts.iter().map(|c| c.end - c.start).sum()
}

/// The session's fights: each kill once, even when two clips show it.
fn fights(sources: &[Source]) -> Vec<Vec<(usize, f64)>> {
    let mut all: Vec<(f64, usize, f64)> = Vec::new();
    for (i, s) in sources.iter().enumerate() {
        for &t in s.moments.iter().filter(|t| **t >= 0.0 && **t < s.secs) {
            all.push((s.from + t, i, t));
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Vec<(usize, f64)>> = Vec::new();
    let mut last: Option<(f64, usize, f64)> = None;
    for (at, i, t) in all {
        match last {
            // The same kill in another clip: the one that shows more of the lead-in.
            Some((prev, pi, pt)) if at - prev < 0.9 => {
                if pi != i && t > pt && pt < PRE_ROLL {
                    if let Some(kill) = out.last_mut().and_then(|f| f.last_mut()) {
                        *kill = (i, t);
                    }
                    last = Some((prev, i, t));
                }
                continue;
            }
            Some((prev, _, _)) if at - prev <= FIGHT_GAP => {
                if let Some(fight) = out.last_mut() {
                    fight.push((i, t));
                }
            }
            _ => out.push(vec![(i, t)]),
        }
        last = Some((at, i, t));
    }
    out
}

fn cuts_of(fight: &[(usize, f64)], sources: &[Source], pre: f64) -> Vec<Cut> {
    let mut out: Vec<Cut> = Vec::new();
    for &(source, at) in fight {
        let (start, end) = ((at - pre).max(0.0), (at + POST_ROLL).min(sources[source].secs));
        match out.last_mut() {
            Some(last) if last.source == source && start - last.end < 0.8 => {
                last.end = last.end.max(end);
                last.moments.push(at);
            }
            _ => out.push(Cut { source, start, end, moments: vec![at] }),
        }
    }
    out
}

/// The best fights that fit, in the order they were played.
fn plan(sources: &[Source]) -> Vec<Cut> {
    let fights = fights(sources);
    let mut ranked: Vec<usize> = (0..fights.len()).collect();
    ranked.sort_by_key(|i| std::cmp::Reverse(fights[*i].len()));
    let mut kept: Vec<usize> = Vec::new();
    let mut secs = 0.0;
    for i in ranked {
        let t = total(&cuts_of(&fights[i], sources, PRE_ROLL));
        if kept.is_empty() || secs + t <= MAX_SECS {
            kept.push(i);
            secs += t;
        }
    }
    kept.sort_unstable();
    let flat = |pre: f64| -> Vec<Cut> { kept.iter().flat_map(|i| cuts_of(&fights[*i], sources, pre)).collect() };
    let mut pre = PRE_ROLL;
    let mut cuts = flat(pre);
    while !cuts.is_empty() && total(&cuts) < COMFORT_SECS && pre < 6.0 {
        pre += 0.4;
        cuts = flat(pre);
    }
    // One endless fight: its end is the best part.
    while cuts.len() > 1 && total(&cuts) > MAX_SECS {
        cuts.remove(0);
    }
    cuts
}

/// Moves each cut's start so that every change of shot falls on a beat.
fn on_the_beat(cuts: &mut [Cut], sources: &[Source], period: f64) {
    for k in 0..cuts.len() {
        let floor = match k.checked_sub(1) {
            Some(p) if cuts[p].source == cuts[k].source && cuts[p].end <= cuts[k].start => cuts[p].end,
            _ => 0.0,
        };
        let secs = sources[cuts[k].source].secs;
        let c = &mut cuts[k];
        let mut beats = ((c.end - c.start) / period).round().max(1.0);
        while beats > 1.0 && beats * period > secs - floor {
            beats -= 1.0;
        }
        let len = beats * period;
        c.start = c.end - len;
        if c.start < floor {
            c.start = floor;
            c.end = (floor + len).min(secs);
        }
    }
}

const RATE: usize = 11_025;
const HOP: usize = 110;

/// Tempo and first beat of the liveliest part of the music.
fn find_beat(samples: &[f32], want_secs: f64) -> Option<Beat> {
    let fps = RATE as f64 / HOP as f64;
    let energy: Vec<f32> = samples.chunks_exact(HOP).map(|c| c.iter().map(|s| s * s).sum::<f32>() / HOP as f32).collect();
    let need = (want_secs * fps) as usize;
    if energy.len() < (4.0 * fps) as usize {
        return None;
    }
    // Where the music is loudest: the drop rather than the intro.
    let win = need.min(energy.len());
    let mut sum: f64 = energy[..win].iter().map(|e| f64::from(*e)).sum();
    let (mut best, mut at) = (sum, 0);
    for i in win..energy.len() {
        sum += f64::from(energy[i]) - f64::from(energy[i - win]);
        if sum > best * 1.02 {
            best = sum;
            at = i + 1 - win;
        }
    }
    let part = &energy[at..at + win];
    let mut onset = vec![0.0f32; part.len()];
    for i in 1..part.len() {
        onset[i] = ((part[i] + 1e-6).ln() - (part[i - 1] + 1e-6).ln()).max(0.0) * part[i].sqrt();
    }
    let soft: Vec<f32> = (0..onset.len())
        .map(|i| onset[i] + 0.5 * (onset[i.saturating_sub(1)] + onset[(i + 1).min(onset.len() - 1)]))
        .collect();
    let mean = soft.iter().sum::<f32>() / soft.len() as f32;
    if mean <= 1e-7 {
        return None;
    }
    // A comb of beats laid over the attacks: the one that catches the most wins.
    let score = |period: f64, phase: f64| -> f64 {
        let (mut t, mut s, mut n) = (phase, 0.0, 0u32);
        while (t as usize) < soft.len() {
            s += f64::from(soft[t as usize]);
            n += 1;
            t += period;
        }
        s / f64::from(n.max(1))
    };
    let mut found = (0.0, 0.0, 0.0);
    let mut bpm = 80.0;
    while bpm <= 170.0 {
        let period = 60.0 / bpm * fps;
        // Half and double tempo catch as much: lean towards the usual ones.
        let lean = 1.0 - 0.15 * ((bpm / 120.0f64).log2().abs());
        for phase in 0..period as usize {
            let s = score(period, phase as f64 + 0.5) * lean;
            if s > found.0 {
                found = (s, period, phase as f64);
            }
        }
        bpm += 0.1;
    }
    Some(Beat { start: (at as f64 + found.2) / fps, period: found.1 / fps })
}

fn quiet(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // No window, and after everything else: a game may be starting again.
        cmd.creation_flags(0x0800_0000 | 0x0000_4000);
    }
    cmd
}

fn read_music(path: &Path) -> Option<Vec<f32>> {
    let out = quiet("ffmpeg")
        .args(["-v", "error", "-t", "360", "-i"])
        .arg(path)
        .args(["-map", "0:a:0", "-ac", "1", "-ar", "11025", "-f", "s16le", "-"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let samples: Vec<f32> = out.stdout.chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0).collect();
    (samples.len() > RATE).then_some(samples)
}

fn has_audio(path: &Path) -> bool {
    quiet("ffprobe")
        .args(["-v", "error", "-select_streams", "a:0", "-show_entries", "stream=index", "-of", "csv=p=0"])
        .arg(path)
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|o| !o.stdout.trim_ascii().is_empty())
}

fn filter_graph(cuts: &[Cut], sound: &[bool], music: Option<usize>, logo: Option<usize>) -> String {
    let mut g = String::new();
    for (i, c) in cuts.iter().enumerate() {
        let len = c.end - c.start;
        g += &format!(
            "[{i}:v]fps=60,trim=duration={len:.4},setpts=PTS-STARTPTS,split=2[b{i}][m{i}];\
             [b{i}]scale=270:480:force_original_aspect_ratio=increase,crop=270:480,boxblur=10:2,scale=1080:1920,eq=brightness=-0.14[bg{i}];\
             [m{i}]crop='min(iw,ih*3/4)':ih,scale=1080:1440:flags=lanczos[fg{i}];\
             [bg{i}][fg{i}]overlay=0:240"
        );
        g += &format!(",setsar=1,format=yuv420p[v{i}];");
        if sound[i] {
            g += &format!(
                "[{i}:a:0]aresample=48000:async=1,aformat=channel_layouts=stereo,apad,atrim=duration={len:.4},asetpts=PTS-STARTPTS,\
                 afade=t=in:d=0.03,afade=t=out:st={:.4}:d=0.03[a{i}];",
                (len - 0.03).max(0.0)
            );
        } else {
            g += &format!("anullsrc=r=48000:cl=stereo,atrim=duration={len:.4}[a{i}];");
        }
    }
    for i in 0..cuts.len() {
        g += &format!("[v{i}][a{i}]");
    }
    g += &format!("concat=n={}:v=1:a=1[cv][ca];", cuts.len());
    match logo {
        Some(n) => {
            g += &format!("[{n}:v]scale=88:88[logo];[cv][logo]overlay=x=(W-w)/2:y=118[v];");
        }
        None => g += "[cv]null[v];",
    }
    let secs = total(cuts);
    match music {
        Some(n) => {
            g += &format!(
                "[ca]volume=0.7[game];[{n}:a:0]aresample=48000,aformat=channel_layouts=stereo,volume=0.75,apad,atrim=duration={secs:.4},\
                 afade=t=out:st={:.4}:d=0.8[mus];[game][mus]amix=inputs=2:duration=first:normalize=0,alimiter=limit=0.95[a]",
                (secs - 0.8).max(0.0)
            );
        }
        None => g += "[ca]anull[a]",
    }
    g
}

/// Writes the reel. Returns its length and where the titles are.
fn render(sources: &[Source], music: Option<&Path>, logo: bool, out: &Path) -> Result<(f64, Vec<ClipMarker>), String> {
    let mut cuts = plan(sources);
    let mut song = None;
    if let Some(path) = music {
        let samples = read_music(path)
            .ok_or_else(|| crate::tr!("Musique illisible : choisis un autre fichier", "Can't read the music: pick another file"))?;
        let beat = find_beat(&samples, total(&cuts) + 2.0);
        if let Some(b) = beat {
            on_the_beat(&mut cuts, sources, b.period);
        }
        song = Some((path, beat.map_or(0.0, |b| b.start)));
    }
    let secs = total(&cuts);
    if cuts.is_empty() {
        return Err(crate::tr!(
            "Pas encore de moment fort : joue une partie avec cette version de Kuro, puis réessaie",
            "No highlight yet: play a game with this version of Kuro, then try again"
        ));
    }

    let mut inputs: Vec<std::ffi::OsString> = Vec::new();
    let mut sound = Vec::new();
    for c in &cuts {
        let path = &sources[c.source].path;
        inputs.extend(["-ss".into(), format!("{:.4}", c.start).into(), "-t".into(), format!("{:.4}", c.end - c.start + 0.2).into(), "-i".into()]);
        inputs.push(path.into());
        sound.push(has_audio(path));
    }
    let mut next = cuts.len();
    let music_input = song.map(|(path, from)| {
        inputs.extend(["-ss".into(), format!("{from:.4}").into(), "-i".into()]);
        inputs.push(path.into());
        next += 1;
        next - 1
    });
    let logo_png = std::env::temp_dir().join(format!("kuro-reel-logo-{}.png", std::process::id()));
    let logo_input = (logo && fs::write(&logo_png, include_bytes!("../icons/128x128.png")).is_ok()).then(|| {
        inputs.push("-i".into());
        inputs.push((&logo_png).into());
        next
    });
    let graph = filter_graph(&cuts, &sound, music_input, logo_input);

    let encoders: &[&[&str]] = &[
        &["-c:v", "h264_nvenc", "-preset", "p5"],
        #[cfg(target_os = "windows")]
        &["-c:v", "h264_amf", "-quality", "quality"],
        #[cfg(not(target_os = "macos"))]
        &["-c:v", "h264_qsv"],
        #[cfg(target_os = "macos")]
        &["-c:v", "h264_videotoolbox"],
        &["-c:v", "libx264", "-preset", "veryfast"],
    ];
    let mut last_error = String::new();
    let mut done = false;
    for enc in encoders {
        let result = quiet("ffmpeg")
            .args(["-y", "-hide_banner", "-loglevel", "error"])
            .args(&inputs)
            .args(["-filter_complex", &graph, "-map", "[v]", "-map", "[a]", "-t", &format!("{secs:.4}")])
            .args(*enc)
            .args(["-b:v", "12M", "-maxrate", "16M", "-bufsize", "24M", "-pix_fmt", "yuv420p"])
            .args(["-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart"])
            .arg(out)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output();
        match result {
            Ok(o) if o.status.success() && out.exists() => {
                done = true;
                break;
            }
            #[cfg(test)]
            Ok(o) => {
                last_error = String::from_utf8_lossy(&o.stderr).to_string();
                println!("{enc:?}: {last_error}");
            }
            #[cfg(not(test))]
            Ok(o) => last_error = String::from_utf8_lossy(&o.stderr).lines().filter(|l| !l.trim().is_empty()).take(3).collect::<Vec<_>>().join(" · "),
            Err(e) => last_error = e.to_string(),
        }
        let _ = fs::remove_file(out);
    }
    let _ = fs::remove_file(&logo_png);
    if !done {
        return Err(crate::tr!("Le Reel n'a pas pu être créé : {last_error}", "The Reel couldn't be made: {last_error}"));
    }
    let mut markers = Vec::new();
    let mut from = 0.0;
    for c in &cuts {
        for at in &c.moments {
            markers.push(ClipMarker { time_sec: from + at - c.start, label: "Kill".into(), kind: "autoclip".into() });
        }
        from += c.end - c.start;
    }
    Ok((secs, markers))
}

fn game_of(c: &CaptureItem) -> String {
    c.game_name.clone().unwrap_or_default().to_lowercase()
}

/// The clips a reel can be cut from, oldest first: automatic, with exact markers.
fn usable(items: Vec<CaptureItem>) -> Vec<CaptureItem> {
    let mut clips: Vec<CaptureItem> =
        items.into_iter().filter(|c| c.auto_captured && c.kind == "clip" && c.footage_start.is_some()).collect();
    clips.sort_by(|a, b| a.footage_start.unwrap_or_default().total_cmp(&b.footage_start.unwrap_or_default()));
    clips
}

/// The last session of one game (`game`, or the one played last).
fn last_session(items: Vec<CaptureItem>, game: Option<&str>) -> Vec<CaptureItem> {
    let mut clips = usable(items);
    if let Some(game) = game {
        clips.retain(|c| game_of(c) == game.to_lowercase());
    }
    if let Some(newest) = clips.last().cloned() {
        clips.retain(|c| {
            game_of(c) == game_of(&newest)
                && newest.footage_start.unwrap_or_default() - c.footage_start.unwrap_or_default() <= SESSION_SECS
        });
    }
    clips
}

pub fn create_last(app: &AppHandle, game: Option<&str>) -> Result<CaptureItem, String> {
    create(app, last_session(capture::list_captures(app), game))
}

/// Makes a reel of these clips (one game's) and adds it to the captures.
fn create(app: &AppHandle, clips: Vec<CaptureItem>) -> Result<CaptureItem, String> {
    if !capture::is_ffmpeg_available() {
        return Err(crate::tr!("FFmpeg introuvable dans le PATH système", "FFmpeg was not found in the system PATH"));
    }
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err(crate::tr!("Un Reel est déjà en préparation", "A Reel is already being made"));
    }
    struct Free;
    impl Drop for Free {
        fn drop(&mut self) {
            BUSY.store(false, Ordering::SeqCst);
        }
    }
    let _free = Free;

    let sources: Vec<Source> = clips
        .iter()
        .filter(|c| Path::new(&c.path).exists())
        .map(|c| Source {
            path: PathBuf::from(&c.path),
            secs: capture::probe_duration_secs(Path::new(&c.path)),
            from: c.footage_start.unwrap_or_default(),
            moments: c.markers.iter().filter(|m| m.kind == "autoclip").map(|m| m.time_sec).collect(),
        })
        .collect();
    let settings = load_settings(app).capture;
    let music = Some(settings.reel_music.trim()).filter(|m| !m.is_empty()).map(PathBuf::from);
    if let Some(m) = music.as_ref().filter(|m| !m.exists()) {
        return Err(crate::tr!("Musique introuvable : {}", "Music file not found: {}", m.display()));
    }
    let (filename, out) = capture::new_capture_path(app, "reel")?;
    let (_, markers) = render(&sources, music.as_deref(), settings.reel_logo, &out)?;
    let game = clips.last().and_then(|c| c.game_name.clone());
    let item = capture::register_capture(app, &filename, &out, game, REEL_LABEL, markers)?;
    let _ = app.emit("capture-created", item.clone());
    Ok(item)
}

/// After a session: a reel for each game that has clips, in the background.
pub fn create_after_session(app: &AppHandle, since: SystemTime) {
    let app = app.clone();
    std::thread::spawn(move || {
        let since = since.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64();
        let mut left = usable(capture::list_captures(&app));
        left.retain(|c| c.footage_start.is_some_and(|t| t >= since - 60.0));
        while let Some(game) = left.last().map(game_of) {
            let (clips, rest) = left.into_iter().partition(|c| game_of(c) == game);
            left = rest;
            match create(&app, clips) {
                Ok(item) => crate::overlay::show_overlay_notification(
                    &app,
                    "autoclip",
                    crate::tr!("Ton Kuro Reel est prêt", "Your Kuro Reel is ready"),
                    item.game_name.unwrap_or_default(),
                ),
                Err(e) => capture::record_engine_event(crate::tr!("Kuro Reel non créé : {e}", "Kuro Reel not made: {e}")),
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(from: f64, moments: &[f64]) -> Source {
        Source { path: PathBuf::from("x.mp4"), secs: 30.0, from, moments: moments.to_vec() }
    }

    #[test]
    fn every_kill_is_shown_once() {
        // Two clips of the same round: the kill at 1010 is in both.
        let sources = [source(1000.0, &[1.0, 10.0]), source(985.0, &[16.2, 25.1])];
        let f = fights(&sources);
        assert_eq!(f, vec![vec![(1, 16.2), (0, 10.0)]]);
        for c in plan(&sources) {
            assert!(c.moments.iter().all(|t| *t - c.start >= 2.0 && c.end - t >= 1.0), "{c:?}");
        }
        assert_eq!(fights(&[source(0.0, &[2.0, 8.0, 28.0])]).len(), 2);
        assert!(plan(&[source(0.0, &[])]).is_empty());
    }

    #[test]
    fn keeps_the_best_within_the_time() {
        let mut all: Vec<Source> = (0..12).map(|i| source(i as f64 * 100.0, &[12.0, 25.0])).collect();
        all.push(source(5000.0, &[5.0, 15.0, 25.0]));
        let cuts = plan(&all);
        assert!(total(&cuts) <= MAX_SECS, "{}", total(&cuts));
        assert!(cuts.iter().any(|c| c.source == 12), "the triple is in");
        assert!(cuts.windows(2).all(|w| w[0].source <= w[1].source), "in the order played");
        // A lone kill gets a longer lead-in.
        assert!(total(&plan(&[source(0.0, &[20.0])])) > 6.0);
        // A whole team wiped slowly: still a short.
        let long: Vec<Source> = (0..14).map(|i| source(i as f64 * 10.0, &[8.0])).collect();
        assert!(total(&plan(&long)) <= MAX_SECS);
    }

    #[test]
    fn every_cut_lands_on_a_beat() {
        let sources = [source(0.0, &[2.0, 8.0, 29.5]), source(500.0, &[1.0, 6.0])];
        let mut cuts = plan(&sources);
        let period = 60.0 / 128.0;
        on_the_beat(&mut cuts, &sources, period);
        let mut t = 0.0;
        for c in &cuts {
            assert!(c.start >= 0.0 && c.end <= 30.0 + 1e-6 && c.end > c.start, "{c:?}");
            assert!(c.moments.iter().all(|m| *m > c.start && *m < c.end), "{c:?}");
            t += c.end - c.start;
            assert!((t / period - (t / period).round()).abs() < 0.01, "{t}");
        }
    }

    #[test]
    fn a_reel_is_one_session_of_one_game() {
        let clip = |game: &str, at: Option<f64>| CaptureItem {
            id: String::new(),
            filename: String::new(),
            path: String::new(),
            kind: "clip".into(),
            created_at: 0,
            size_bytes: 0,
            game_name: Some(game.into()),
            auto_captured: true,
            trigger_label: None,
            pinned: false,
            custom_title: None,
            markers: Vec::new(),
            footage_start: at,
        };
        let all = vec![
            clip("Valorant", Some(100_000.0)),
            clip("VALORANT", Some(99_000.0)),
            clip("Valorant", Some(10_000.0)),
            clip("Fortnite", Some(99_500.0)),
            clip("Valorant", None),
        ];
        assert_eq!(last_session(all.clone(), None).len(), 2);
        assert_eq!(last_session(all, Some("fortnite")).len(), 1);
    }

    #[test]
    fn finds_the_beat() {
        for bpm in [92.0, 128.0, 150.0] {
            let period = 60.0 / bpm;
            let mut s = vec![0.0f32; RATE * 40];
            let mut t = 0.31;
            while t < 39.8 {
                let at = (t * RATE as f64) as usize;
                for i in 0..900 {
                    s[at + i] += (i as f32 * 0.05).sin() * (-(i as f32) / 250.0).exp();
                }
                t += period;
            }
            let b = find_beat(&s, 25.0).unwrap();
            assert!((60.0 / b.period - bpm).abs() < 0.4, "{bpm}: {}", 60.0 / b.period);
            let off = ((b.start - 0.31) / period).rem_euclid(1.0);
            assert!(off.min(1.0 - off) * period < 0.04, "{bpm}: {off}");
        }
        assert_eq!(find_beat(&vec![0.0; RATE * 20], 10.0), None);
    }

    /// A real reel: `KURO_REEL_CLIPS=<dir> KURO_REEL_NAMES=a.mp4,b.mp4 KURO_REEL_MUSIC=x.mp3 KURO_REEL_OUT=out.mp4`
    #[test]
    #[ignore]
    fn real_reel() {
        let var = |n: &str| std::env::var(n).ok();
        let (Some(dir), Some(names), Some(out)) = (var("KURO_REEL_CLIPS"), var("KURO_REEL_NAMES"), var("KURO_REEL_OUT")) else { return };
        let meta: serde_json::Value = serde_json::from_slice(&fs::read(Path::new(&dir).join("captures_meta.json")).unwrap()).unwrap();
        let sources: Vec<Source> = names
            .split(',')
            .map(|n| Source {
                path: Path::new(&dir).join(n),
                secs: capture::probe_duration_secs(&Path::new(&dir).join(n)),
                from: meta[n]["footage_start"].as_f64().unwrap_or_default(),
                moments: meta[n]["markers"].as_array().unwrap().iter().filter_map(|m| m["time_sec"].as_f64()).collect(),
            })
            .collect();
        let t = std::time::Instant::now();
        let music = var("KURO_REEL_MUSIC").map(PathBuf::from);
        for c in plan(&sources) {
            println!("{c:?}");
        }
        println!("{:?} in {:?}", render(&sources, music.as_deref(), true, Path::new(&out)), t.elapsed());
    }
}
