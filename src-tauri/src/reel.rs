//! Kuro Reel: a vertical video of a session's best moments, cut around each
//! kill and on the beat of the player's music. All on this PC, with ffmpeg.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter};

use crate::capture;
use crate::models::{CaptureItem, ClipMarker};
use crate::storage::load_settings;

pub const REEL_LABEL: &str = "Kuro Reel";
/// Longest reel: a short that is watched to the end.
const MAX_SECS: f64 = 30.0;
const MIN_SECS: f64 = 4.0;
/// Below this, the cuts start earlier to give the video some body.
const COMFORT_SECS: f64 = 15.0;
/// Kills further apart are another fight, with its own clip.
const FIGHT_GAP: f64 = 15.0;
const POST_ROLL: f64 = 1.1;
/// Clips saved within this time of the newest one: the same session.
const SESSION_SECS: u64 = 6 * 3600;

static BUSY: AtomicBool = AtomicBool::new(false);

/// One clip a reel may draw from.
#[derive(Clone, Debug)]
pub struct Source {
    pub path: PathBuf,
    pub secs: f64,
    pub label: String,
    pub markers: Vec<ClipMarker>,
}

#[derive(Clone, Debug, PartialEq)]
struct Cut {
    source: usize,
    start: f64,
    end: f64,
    /// Words popping up: (seconds into the clip, text).
    titles: Vec<(f64, String)>,
}

/// The beat of a piece of music, from `start` seconds into the file.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Beat {
    start: f64,
    period: f64,
}

/// The kills of the clip's own fight, the last one: (time, elimination).
/// A 30 s clip can also show the end of the fight before, which has its clip.
fn fight(s: &Source) -> Vec<(f64, bool)> {
    let mut marks: Vec<(f64, bool)> = s
        .markers
        .iter()
        .filter(|m| m.kind == "autoclip" && (m.label == "Elimination" || m.label == "Knock"))
        .filter(|m| m.time_sec >= 0.0 && m.time_sec < s.secs)
        .map(|m| (m.time_sec, m.label == "Elimination"))
        .collect();
    marks.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some(last) = marks.iter().rposition(|m| m.1) else { return Vec::new() };
    marks.truncate(last + 1);
    let mut from = last;
    while from > 0 && marks[from].0 - marks[from - 1].0 <= FIGHT_GAP {
        from -= 1;
    }
    marks.split_off(from)
}

fn kills_in_label(label: &str) -> usize {
    match label {
        "Double Kill" => 2,
        "Triple Kill" => 3,
        l => l.strip_prefix("Multi Kill (").and_then(|r| r.trim_end_matches(')').parse().ok()).unwrap_or(0),
    }
}

fn streak_word(n: usize) -> Option<String> {
    match n {
        0 | 1 => None,
        2 => Some("DOUBLE".into()),
        3 => Some("TRIPLE".into()),
        n => Some(format!("{n} KILLS")),
    }
}

/// "Long Distance Shot (107 m)" → "107 M".
fn distance_word(label: &str) -> Option<String> {
    let inside = label.split_once("Shot (")?.1.strip_suffix(" m)")?;
    inside.parse::<u32>().ok().map(|m| format!("{m} M"))
}

fn cuts_of(index: usize, s: &Source, pre: f64) -> Vec<Cut> {
    let marks = fight(s);
    let elims = marks.iter().filter(|m| m.1).count();
    let mut out: Vec<Cut> = Vec::new();
    let mut count = 0;
    let mut seen = 0;
    for (at, elim) in marks {
        let (start, end) = ((at - pre).max(0.0), (at + POST_ROLL).min(s.secs));
        let mut title = None;
        if elim {
            count += 1;
            seen += 1;
            if seen == elims {
                // Two kills in the same second share one marker: the label knows.
                count = count.max(kills_in_label(&s.label));
            }
            title = streak_word(count);
            if seen == elims && count == 1 {
                title = distance_word(&s.label);
            }
        }
        let title = title.map(|t| (at, t));
        match out.last_mut() {
            Some(last) if start - last.end < 0.8 => {
                last.end = end;
                last.titles.extend(title);
            }
            _ => out.push(Cut { source: index, start, end, titles: title.into_iter().collect() }),
        }
    }
    out
}

fn total(cuts: &[Cut]) -> f64 {
    cuts.iter().map(|c| c.end - c.start).sum()
}

/// The best clips that fit, in the order they were played.
fn plan(sources: &[Source]) -> Vec<Cut> {
    let cut_with = |pre: f64, wanted: Option<&[usize]>| -> Vec<(usize, Vec<Cut>)> {
        (0..sources.len())
            .filter(|i| wanted.is_none_or(|w| w.contains(i)))
            .map(|i| (i, cuts_of(i, &sources[i], pre)))
            .filter(|(_, c)| !c.is_empty())
            .collect()
    };
    let mut ranked = cut_with(2.2, None);
    let score = |i: usize| {
        let s = &sources[i];
        let kills = fight(s).iter().filter(|m| m.1).count().max(kills_in_label(&s.label));
        kills * 10 + if distance_word(&s.label).is_some() { 15 } else { 0 }
    };
    ranked.sort_by_key(|(i, _)| std::cmp::Reverse(score(*i)));
    let mut kept: Vec<usize> = Vec::new();
    let mut secs = 0.0;
    for (i, cuts) in &ranked {
        let t = total(cuts);
        if kept.is_empty() || secs + t <= MAX_SECS {
            kept.push(*i);
            secs += t;
        }
    }
    let flat = |pre: f64| -> Vec<Cut> { cut_with(pre, Some(&kept)).into_iter().flat_map(|(_, c)| c).collect() };
    let mut pre = 2.2;
    let mut cuts = flat(pre);
    while total(&cuts) < COMFORT_SECS && pre < 6.0 {
        pre += 0.4;
        cuts = flat(pre);
    }
    cuts
}

/// Moves each cut's start so that every change of shot falls on a beat.
fn on_the_beat(cuts: &mut [Cut], sources: &[Source], period: f64) {
    for k in 0..cuts.len() {
        let floor = match k.checked_sub(1) {
            Some(p) if cuts[p].source == cuts[k].source => cuts[p].end,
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

/// A bold font every system has, as a drawtext option.
fn font_option() -> String {
    #[cfg(target_os = "windows")]
    {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()).replace('\\', "/");
        for name in ["impact.ttf", "arialbd.ttf"] {
            let file = format!("{root}/Fonts/{name}");
            if Path::new(&file).exists() {
                return format!("fontfile='{}'", file.replace(':', "\\:"));
            }
        }
    }
    #[cfg(target_os = "macos")]
    if Path::new("/System/Library/Fonts/Supplemental/Impact.ttf").exists() {
        return "fontfile='/System/Library/Fonts/Supplemental/Impact.ttf'".into();
    }
    "font='Sans Bold'".into()
}

/// Some ffmpeg builds can't write text: the reel then goes without.
fn can_write_text() -> bool {
    quiet("ffmpeg")
        .args(["-hide_banner", "-filters"])
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains(" drawtext "))
}

fn filter_graph(cuts: &[Cut], sound: &[bool], music: Option<usize>, logo: Option<usize>, text: bool) -> String {
    let font = font_option();
    let mut g = String::new();
    for (i, c) in cuts.iter().enumerate() {
        let len = c.end - c.start;
        g += &format!(
            "[{i}:v]fps=60,trim=duration={len:.4},setpts=PTS-STARTPTS,split=2[b{i}][m{i}];\
             [b{i}]scale=270:480:force_original_aspect_ratio=increase,crop=270:480,boxblur=10:2,scale=1080:1920,eq=brightness=-0.14[bg{i}];\
             [m{i}]crop='min(iw,ih*3/4)':ih,scale=1080:1440:flags=lanczos[fg{i}];\
             [bg{i}][fg{i}]overlay=0:240"
        );
        if text {
            for (at, word) in &c.titles {
                let t = at - c.start;
                // Lands in three sizes: a size that changes at every frame crashes ffmpeg.
                for (size, from, to) in [(260, 0.0, 0.05), (210, 0.05, 0.1), (170, 0.1, 1.6)] {
                    g += &format!(
                        ",drawtext={font}:text='{word}':fontcolor=white:borderw=10:bordercolor=black:x=(w-tw)/2:y=390-th/2:\
                         fontsize={size}:enable='gte(t,{:.3})*lt(t,{:.3})'",
                        t + from,
                        t + to
                    );
                }
            }
        }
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
            g += &format!("[{n}:v]scale=72:72[logo];[cv][logo]overlay=x={}:y=128", if text { 436 } else { 504 });
            if text {
                g += &format!(",drawtext={font}:text='KURO':fontcolor=white:fontsize=56:x=528:y=164-th/2");
            }
            g += "[v];";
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
pub fn render(sources: &[Source], music: Option<&Path>, logo: bool, out: &Path) -> Result<(f64, Vec<ClipMarker>), String> {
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
    if secs < MIN_SECS {
        return Err(crate::tr!(
            "Pas assez de moments forts pour un Reel : il faut au moins une élimination dans un clip automatique",
            "Not enough highlights for a Reel: it needs at least one elimination in an auto-clip"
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
    let graph = filter_graph(&cuts, &sound, music_input, logo_input, can_write_text());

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
        for (at, word) in &c.titles {
            markers.push(ClipMarker { time_sec: from + at - c.start, label: word.clone(), kind: "autoclip".into() });
        }
        from += c.end - c.start;
    }
    Ok((secs, markers))
}

fn is_fortnite(c: &CaptureItem) -> bool {
    c.game_name.as_deref().is_some_and(|g| g.to_ascii_lowercase().contains("fortnite"))
}

/// The Fortnite auto-clips of the last session, oldest first.
fn last_session(items: Vec<CaptureItem>) -> Vec<CaptureItem> {
    let mut clips: Vec<CaptureItem> = items.into_iter().filter(|c| c.auto_captured && c.kind == "clip" && is_fortnite(c)).collect();
    clips.sort_by_key(|c| c.created_at);
    let newest = clips.last().map_or(0, |c| c.created_at);
    clips.retain(|c| newest - c.created_at <= SESSION_SECS);
    clips
}

/// Makes a reel of these clips and adds it to the captures.
pub fn create(app: &AppHandle, clips: Option<Vec<CaptureItem>>) -> Result<CaptureItem, String> {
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

    let clips = clips.unwrap_or_else(|| last_session(capture::list_captures(app)));
    let sources: Vec<Source> = clips
        .iter()
        .filter(|c| Path::new(&c.path).exists())
        .map(|c| Source {
            path: PathBuf::from(&c.path),
            secs: capture::probe_duration_secs(Path::new(&c.path)),
            label: c.trigger_label.clone().unwrap_or_default(),
            markers: c.markers.clone(),
        })
        .collect();
    let settings = load_settings(app).capture;
    let music = Some(settings.reel_music.trim()).filter(|m| !m.is_empty()).map(PathBuf::from);
    if let Some(m) = music.as_ref().filter(|m| !m.exists()) {
        return Err(crate::tr!("Musique introuvable : {}", "Music file not found: {}", m.display()));
    }
    let (filename, out) = capture::new_capture_path(app, "reel")?;
    let (_, markers) = render(&sources, music.as_deref(), settings.reel_logo, &out)?;
    let item = capture::register_capture(app, &filename, &out, Some("Fortnite".into()), REEL_LABEL, markers)?;
    let _ = app.emit("capture-created", item.clone());
    Ok(item)
}

/// After a session: makes the reel in the background and says when it's ready.
pub fn create_after_session(app: &AppHandle, clips: Vec<CaptureItem>) {
    let app = app.clone();
    std::thread::spawn(move || match create(&app, Some(clips)) {
        Ok(_) => crate::overlay::show_overlay_notification(
            &app,
            "autoclip",
            crate::tr!("Ton Kuro Reel est prêt", "Your Kuro Reel is ready"),
            "Fortnite".to_string(),
        ),
        Err(e) => capture::record_engine_event(crate::tr!("Kuro Reel non créé : {e}", "Kuro Reel not made: {e}")),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(label: &str, marks: &[(f64, &str)]) -> Source {
        Source {
            path: PathBuf::from("x.mp4"),
            secs: 30.0,
            label: label.into(),
            markers: marks.iter().map(|(t, l)| ClipMarker { time_sec: *t, label: (*l).into(), kind: "autoclip".into() }).collect(),
        }
    }

    #[test]
    fn cuts_around_the_clips_own_fight() {
        // The kill at 4 s belongs to an earlier fight.
        let s = source("Double Kill", &[(4.0, "Elimination"), (20.0, "Elimination"), (26.0, "Elimination")]);
        let cuts = cuts_of(0, &s, 2.2);
        assert_eq!(cuts.len(), 2);
        assert!(cuts[0].titles.is_empty());
        assert_eq!(cuts[1].titles, vec![(26.0, "DOUBLE".to_string())]);
        // Both kills in the same second: one marker, still a double.
        let s = source("Double Kill", &[(24.0, "Elimination")]);
        assert_eq!(cuts_of(0, &s, 2.2)[0].titles[0].1, "DOUBLE");
        let s = source("Long Distance Shot (107 m)", &[(24.0, "Elimination")]);
        assert_eq!(cuts_of(0, &s, 2.2)[0].titles[0].1, "107 M");
        assert!(cuts_of(0, &source("Double Kill", &[]), 2.2).is_empty());
    }

    #[test]
    fn keeps_the_best_within_the_time() {
        let mut all: Vec<Source> = (0..12).map(|_| source("Double Kill", &[(15.0, "Elimination"), (25.0, "Elimination")])).collect();
        all.push(source("Triple Kill", &[(5.0, "Elimination"), (15.0, "Elimination"), (25.0, "Elimination")]));
        let cuts = plan(&all);
        assert!(total(&cuts) <= MAX_SECS, "{}", total(&cuts));
        assert!(cuts.iter().any(|c| c.source == 12), "the triple is in");
        assert!(cuts.windows(2).all(|w| w[0].source <= w[1].source), "in the order played");
        // A single kill gets a longer lead-in.
        assert!(total(&plan(&[source("Long Distance Shot (107 m)", &[(20.0, "Elimination")])])) > 6.0);
        assert!(plan(&[]).is_empty());
    }

    #[test]
    fn every_cut_lands_on_a_beat() {
        let sources = [
            source("Triple Kill", &[(2.0, "Elimination"), (8.0, "Elimination"), (29.5, "Elimination")]),
            source("Double Kill", &[(1.0, "Elimination"), (6.0, "Elimination")]),
        ];
        let mut cuts = plan(&sources);
        let period = 60.0 / 128.0;
        on_the_beat(&mut cuts, &sources, period);
        let mut t = 0.0;
        for c in &cuts {
            assert!(c.start >= 0.0 && c.end <= 30.0 + 1e-6 && c.end > c.start, "{c:?}");
            t += c.end - c.start;
            assert!((t / period - (t / period).round()).abs() < 0.01, "{t}");
        }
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
                label: meta[n]["trigger_label"].as_str().unwrap_or_default().into(),
                markers: serde_json::from_value(meta[n]["markers"].clone()).unwrap_or_default(),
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
