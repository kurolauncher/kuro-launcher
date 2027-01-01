use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(target_os = "windows")]
use windows::core::HSTRING;
#[cfg(target_os = "windows")]
use windows::Graphics::Imaging::BitmapDecoder;
#[cfg(target_os = "windows")]
use windows::Media::Ocr::OcrEngine;
#[cfg(target_os = "windows")]
use windows::Storage::{FileAccessMode, StorageFile};

static FRAME_SEQ: AtomicU64 = AtomicU64::new(1);

#[cfg(target_os = "windows")]
fn strip_verbatim_prefix(p: &Path) -> String {
    let s = p.to_string_lossy().to_string();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

/// Keeps COM open for as long as the program runs. Without it, when the last
/// thread using COM closes it (WinVerifyTrust does, to read a signature), Windows
/// unloads the OCR library, even while another thread is running its code: the
/// program crashes. Call it before any WinRT object is made.
#[cfg(target_os = "windows")]
fn keep_com_open() {
    static OPEN: std::sync::Once = std::sync::Once::new();
    OPEN.call_once(|| {
        // Never given back, on purpose.
        let _ = unsafe { windows::Win32::System::Com::CoIncrementMTAUsage() };
    });
}

#[cfg(target_os = "windows")]
fn new_engine() -> windows::core::Result<OcrEngine> {
    keep_com_open();
    OcrEngine::TryCreateFromUserProfileLanguages()
}

// The OCR engine loads its language model on creation: made once per thread
// (the OCR worker), not once per image.
#[cfg(target_os = "windows")]
thread_local! {
    static OCR_ENGINE: Option<OcrEngine> = new_engine().ok();
}

#[cfg(target_os = "windows")]
fn with_engine<T>(f: impl FnOnce(&OcrEngine) -> Option<T>) -> Option<T> {
    OCR_ENGINE.with(|e| e.as_ref().and_then(f))
}

#[cfg(target_os = "windows")]
pub fn ocr_image_file(path: &Path) -> Option<String> {
    keep_com_open();
    let canon = fs::canonicalize(path).ok()?;
    let clean_path = strip_verbatim_prefix(&canon);

    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(clean_path))
        .ok()?
        .get()
        .ok()?;
    let stream = file.OpenAsync(FileAccessMode::Read).ok()?.get().ok()?;
    let decoder = BitmapDecoder::CreateAsync(&stream).ok()?.get().ok()?;
    let bitmap = decoder.GetSoftwareBitmapAsync().ok()?.get().ok()?;
    let result = with_engine(|engine| engine.RecognizeAsync(&bitmap).ok()?.get().ok())?;
    let text = result.Text().ok()?.to_string();
    let trimmed = text.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

/// OCR through the `tesseract` CLI (install the matching language packs, e.g. tesseract-data-eng).
#[cfg(not(target_os = "windows"))]
pub fn ocr_image_file(path: &Path) -> Option<String> {
    let out = Command::new("tesseract")
        .arg(path)
        .arg("stdout")
        .args(["--psm", "6"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// One recognised word and its box, in image pixels.
#[derive(Debug, Clone)]
pub struct OcrWord {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[cfg(target_os = "windows")]
pub fn ocr_image_words(path: &Path) -> Vec<OcrWord> {
    keep_com_open();
    let run = || -> Option<Vec<OcrWord>> {
        let canon = fs::canonicalize(path).ok()?;
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(strip_verbatim_prefix(&canon)))
            .ok()?
            .get()
            .ok()?;
        let stream = file.OpenAsync(FileAccessMode::Read).ok()?.get().ok()?;
        let decoder = BitmapDecoder::CreateAsync(&stream).ok()?.get().ok()?;
        let bitmap = decoder.GetSoftwareBitmapAsync().ok()?.get().ok()?;
        recognize_words(&bitmap)
    };
    run().unwrap_or_default()
}

#[cfg(target_os = "windows")]
fn recognize_words(bitmap: &windows::Graphics::Imaging::SoftwareBitmap) -> Option<Vec<OcrWord>> {
    let result = with_engine(|engine| engine.RecognizeAsync(bitmap).ok()?.get().ok())?;
    let lines = result.Lines().ok()?;
    let mut out = Vec::new();
    for i in 0..lines.Size().ok()? {
        let words = lines.GetAt(i).ok()?.Words().ok()?;
        for j in 0..words.Size().ok()? {
            let word = words.GetAt(j).ok()?;
            let rect = word.BoundingRect().ok()?;
            out.push(OcrWord {
                text: word.Text().ok()?.to_string(),
                x: rect.X,
                y: rect.Y,
                w: rect.Width,
                h: rect.Height,
            });
        }
    }
    Some(out)
}

/// An in-memory picture for the OCR engine (no file on disk).
#[cfg(target_os = "windows")]
fn gray_bitmap(img: &crate::screen_probe::Gray) -> Option<windows::Graphics::Imaging::SoftwareBitmap> {
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Storage::Streams::DataWriter;
    if img.w == 0 || img.h == 0 || img.px.len() != (img.w * img.h) as usize {
        return None;
    }
    keep_com_open();
    let writer = DataWriter::new().ok()?;
    writer.WriteBytes(&img.px).ok()?;
    let buffer = writer.DetachBuffer().ok()?;
    SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Gray8, img.w as i32, img.h as i32).ok()
}

/// Words and their boxes in an in-memory grayscale picture (screen probe).
#[cfg(target_os = "windows")]
pub fn ocr_gray_words(img: &crate::screen_probe::Gray) -> Vec<OcrWord> {
    gray_bitmap(img).and_then(|b| recognize_words(&b)).unwrap_or_default()
}

/// All the text of an in-memory grayscale picture (banners).
#[cfg(target_os = "windows")]
pub fn ocr_gray_text(img: &crate::screen_probe::Gray) -> Option<String> {
    let bitmap = gray_bitmap(img)?;
    let result = with_engine(|engine| engine.RecognizeAsync(&bitmap).ok()?.get().ok())?;
    let text = result.Text().ok()?.to_string();
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

#[cfg(not(target_os = "windows"))]
pub fn ocr_gray_words(_img: &crate::screen_probe::Gray) -> Vec<OcrWord> {
    Vec::new()
}

#[cfg(not(target_os = "windows"))]
pub fn ocr_gray_text(_img: &crate::screen_probe::Gray) -> Option<String> {
    None
}

/// Word boxes through `tesseract … tsv`.
#[cfg(not(target_os = "windows"))]
pub fn ocr_image_words(path: &Path) -> Vec<OcrWord> {
    let Ok(out) = Command::new("tesseract")
        .arg(path)
        .arg("stdout")
        .args(["--psm", "11", "tsv"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .skip(1)
        .filter_map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let text = c.get(11)?.trim();
            if text.is_empty() {
                return None;
            }
            Some(OcrWord {
                text: text.to_string(),
                x: c.get(6)?.parse().ok()?,
                y: c.get(7)?.parse().ok()?,
                w: c.get(8)?.parse().ok()?,
                h: c.get(9)?.parse().ok()?,
            })
        })
        .collect()
}

/// Frames pulled from one replay segment for OCR.
pub struct ScanFrames {
    /// Center HUD zone (highlight banners such as ACE, CLUTCH, POTG).
    pub hud: Vec<PathBuf>,
    /// VALORANT kill feed, two contrast variants per frame.
    pub feed: Vec<Vec<PathBuf>>,
}

/// White text only (bright and unsaturated), turned black on white: the kill
/// feed draws white names on red or teal plates, which flip OCR polarity.
fn white_text_filter(threshold: u32) -> String {
    format!(
        "format=yuv444p,geq=lum='if(gt(lum(X,Y),{threshold})*lt(abs(cb(X,Y)-128),26)*lt(abs(cr(X,Y)-128),26),0,255)':cb=128:cr=128,format=gray"
    )
}

/// Keyframes read per 3 s segment (one per second with Kuro's GOP). The kill
/// feed stays ~5 s on screen, so one frame per segment never misses a kill;
/// banners (ACE, Clutch) last ~2-3 s: the first and last keyframes. Each
/// image costs ~40 ms of OCR: 4 images instead of 9 per segment.
const HUD_FRAMES: &str = r"select='not(mod(n\,2))'";
const FEED_FRAME: &str = r"select='eq(n\,0)'";

/// Decodes only the keyframes of a segment (one per second with Kuro's GOP),
/// which is far cheaper than decoding every frame, and crops them for OCR.
pub fn extract_scan_frames(ts_path: &Path, out_dir: &Path, game_name: &str, kill_feed: bool) -> ScanFrames {
    let _ = fs::create_dir_all(out_dir);
    let seq = FRAME_SEQ.fetch_add(1, Ordering::Relaxed);
    let game_lower = game_name.to_ascii_lowercase();
    let hud_crop = if game_lower.contains("overwatch") {
        "crop=iw*0.72:ih*0.76:iw*0.14:ih*0.12,eq=contrast=1.45:brightness=0.05"
    } else if game_lower.contains("valorant") {
        "crop=iw*0.70:ih*0.52:iw*0.15:ih*0.06,eq=contrast=1.45:brightness=0.05"
    } else {
        "crop=iw*0.74:ih*0.66:iw*0.13:ih*0.12,eq=contrast=1.45:brightness=0.05"
    };
    // Top-right kill feed. Thresholded at native size (cheap), then upscaled x3:
    // names are small and OCR misses short ones like "Me".
    let feed_crop = "crop=iw*0.32:ih*0.24:iw*0.68:ih*0.07";
    // Bicubic: same OCR hits as lanczos here, at a fraction of the cost.
    let upscale = "scale=iw*3:ih*3:flags=bicubic";

    let hud_pattern = out_dir.join(format!("hud_{seq}_%d.png"));
    let feed_a = out_dir.join(format!("feedA_{seq}_%d.png"));
    let feed_b = out_dir.join(format!("feedB_{seq}_%d.png"));

    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y", "-hide_banner", "-loglevel", "error", "-threads", "1", "-filter_threads", "1", "-skip_frame", "nokey", "-i"])
        .arg(ts_path);
    if kill_feed {
        let graph = format!(
            "[0:v]split=2[h][f];[h]{HUD_FRAMES},{hud_crop}[hud];[f]{FEED_FRAME},{feed_crop},split=2[b][c];[b]{},{upscale}[fa];[c]{},{upscale}[fb]",
            white_text_filter(170),
            white_text_filter(190)
        );
        cmd.args(["-filter_complex", &graph]);
        for (label, pattern) in [("[hud]", &hud_pattern), ("[fa]", &feed_a), ("[fb]", &feed_b)] {
            cmd.args(["-map", label, "-fps_mode", "passthrough", "-frames:v", "2"]).arg(pattern);
        }
    } else {
        cmd.args(["-vf", &format!("{HUD_FRAMES},{hud_crop}"), "-fps_mode", "passthrough", "-frames:v", "2"]).arg(&hud_pattern);
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // Runs during matches: idle priority + EcoQoS so the game never waits on it.
    crate::platform::idle_priority(&mut cmd);
    let status = cmd.spawn().and_then(|mut child| {
        crate::optimizer::eco_qos_helper(child.id());
        child.wait()
    });
    if !matches!(status, Ok(s) if s.success()) {
        return ScanFrames { hud: Vec::new(), feed: Vec::new() };
    }

    let numbered = |pattern: &str| -> Vec<PathBuf> {
        (1..=4)
            .map(|i| out_dir.join(pattern.replace("%d", &i.to_string())))
            .filter(|p| p.exists())
            .collect()
    };
    let hud = numbered(&format!("hud_{seq}_%d.png"));
    let a = numbered(&format!("feedA_{seq}_%d.png"));
    let b = numbered(&format!("feedB_{seq}_%d.png"));
    let feed = a
        .into_iter()
        .enumerate()
        .map(|(i, pa)| std::iter::once(pa).chain(b.get(i).cloned()).collect())
        .collect();
    ScanFrames { hud, feed }
}

fn normalize_for_match(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let lower = match ch {
            'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'à' | 'á' | 'â' | 'ã' | 'ä' => 'a',
            'Ç' | 'ç' => 'c',
            'È' | 'É' | 'Ê' | 'Ë' | 'è' | 'é' | 'ê' | 'ë' => 'e',
            'Ì' | 'Í' | 'Î' | 'Ï' | 'ì' | 'í' | 'î' | 'ï' => 'i',
            'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'Ù' | 'Ú' | 'Û' | 'Ü' | 'ù' | 'ú' | 'û' | 'ü' => 'u',
            '’' | '‘' => '\'',
            other => other.to_ascii_lowercase(),
        };
        out.push(lower);
    }
    out
}

/// Games that show a pop-up naming each player the local player eliminates
/// (only their own kills, never teammates'): Overwatch, Apex Legends, THE FINALS.
pub fn has_elimination_popups(game: &str) -> bool {
    let g = game.to_ascii_lowercase();
    g.contains("overwatch") || g.contains("apex") || g.contains("the finals")
}

/// Elimination pop-ups ("ELIMINATED <name>", "ÉLIMINATION <name>", Apex's
/// "KNOCKED DOWN <name>"): the names after each one, to count each
/// elimination once across frames (a knock then its finish is one kill).
pub fn elimination_victims(text: &str) -> Vec<String> {
    let norm = normalize_for_match(text);
    let tokens: Vec<String> = norm
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect();
    let mut out = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        let knock = t == "knocked" && tokens.get(i + 1).is_some_and(|n| n == "down");
        if knock {
            if let Some(name) = tokens.get(i + 2).filter(|n| n.chars().count() >= 2 && !n.starts_with("elimin")) {
                out.push(name.clone());
            }
        // "28 eliminations" is a score, not a pop-up.
        } else if t.starts_with("elimin") && !t.starts_with("eliminations") {
            // The next word is the eliminated player. "Eliminated BY x" / "éliminé
            // PAR x" is the player's own death, never a kill.
            const NOT_A_NAME: &[&str] = &["by", "par", "you", "vous", "de", "the", "le", "la"];
            if let Some(name) = tokens
                .get(i + 1)
                .filter(|n| n.chars().count() >= 2 && !n.starts_with("elimin") && !NOT_A_NAME.contains(&n.as_str()))
            {
                out.push(name.clone());
            }
        }
    }
    out
}

/// Overwatch: the strip at the top of the screen during someone's Play of the
/// Game, and on the end of match screens. What shows then is not the player's.
pub const OVERWATCH_TOP: (f32, f32, f32, f32) = (0.0, 0.0, 1.0, 0.10);
/// Overwatch: where the plates naming the player's eliminations show.
pub const OVERWATCH_PLATES: (f32, f32, f32, f32) = (0.33, 0.66, 0.34, 0.19);

/// Overwatch: the queue's timer and the name of the waiting map, in small print.
pub const OVERWATCH_WAITING: [(f32, f32, f32, f32); 2] = [(0.44, 0.01, 0.12, 0.06), (0.0, 0.0, 0.24, 0.045)];

/// The small print of one of these places, made bigger for OCR.
pub fn overwatch_small_print(img: &crate::screen_probe::Bgra) -> String {
    use crate::screen_probe::{contrast_gray, upscale};
    let factor = if img.h > 100 { 2 } else { 3 };
    ocr_gray_text(&upscale(&contrast_gray(img, false), factor)).unwrap_or_default()
}

pub fn overwatch_not_playing(top_text: &str) -> bool {
    let norm = normalize_for_match(top_text);
    // "Press F10 to return to the queue": the same key in every language.
    if ["f10", "fio", "f1o", "f 10"].iter().any(|k| has_whole_phrase(&norm, k)) {
        return true;
    }
    let packed: String = norm.chars().filter(|c| c.is_alphanumeric()).collect();
    [
        "actiondelapartie", "playofthegame", "quitterlapartie", "leavegame", "leavematch", "delapartie",
        "gametime", "matchtime", "spielverlassen", "abandonarpartida",
    ]
    .iter()
    .any(|k| packed.contains(k))
}

/// The practice map played while waiting for a match: nothing there is worth a clip.
pub fn overwatch_skirmish(top_text: &str) -> bool {
    let packed: String = normalize_for_match(top_text).chars().filter(|c| c.is_alphanumeric()).collect();
    [
        "skirmish", "escarmouche", "escaramuza", "escaramuca", "schermaglia", "geplankel", "scharmutzel", "potyczka",
        "rolequeue", "openqueue",
    ]
    .iter()
    .any(|k| packed.contains(k))
}

/// The names on Overwatch's elimination plates: one word alone on a line, on a
/// flat bright colour. The banner above ("TRIPLE KILL") has a font OCR can't read.
pub fn overwatch_plates(img: &crate::screen_probe::Bgra) -> Vec<String> {
    use crate::screen_probe::{contrast_gray, upscale};
    let factor = if img.h < 260 { 2 } else { 1 };
    let gray = contrast_gray(img, false);
    let words = ocr_gray_words(&if factor > 1 { upscale(&gray, factor) } else { gray });
    let f = factor as f32;
    let mut out: Vec<String> = Vec::new();
    for w in &words {
        let name: String = w.text.chars().filter(|c| c.is_alphanumeric()).collect();
        if name.chars().count() < 3 || name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        // "4 characters stunned by…" is on a plate too: a name is alone on its line.
        let mid = w.y + w.h / 2.0;
        let alone = !words.iter().any(|o| {
            (o.x, o.y) != (w.x, w.y) && (o.y + o.h / 2.0 - mid).abs() < w.h && o.text.chars().filter(|c| c.is_alphanumeric()).count() >= 3
        });
        let (x, y, ww, h) = (w.x / f, w.y / f, w.w / f, w.h / f);
        if alone && on_flat_colour(img, x, y, ww, h) {
            out.push(name.to_lowercase());
        }
    }
    out
}

/// The edge around a word is one saturated colour on its four sides.
fn on_flat_colour(img: &crate::screen_probe::Bgra, x: f32, y: f32, w: f32, h: f32) -> bool {
    let at = |px: f32, py: f32| -> Option<[i32; 3]> {
        if px < 0.0 || py < 0.0 || px >= img.w as f32 || py >= img.h as f32 {
            return None;
        }
        let i = ((py as u32 * img.w + px as u32) * 4) as usize;
        Some([i32::from(img.px[i]), i32::from(img.px[i + 1]), i32::from(img.px[i + 2])])
    };
    let mut seen: Vec<[i32; 3]> = Vec::new();
    for k in 0..=6 {
        let px = x + w * k as f32 / 6.0;
        seen.extend(at(px, y - h * 0.22));
        seen.extend(at(px, y + h * 1.22));
    }
    seen.extend(at(x + w + h * 0.25, y + h / 2.0));
    if seen.len() < 12 {
        return false;
    }
    let mut mid = [0i32; 3];
    for (c, m) in mid.iter_mut().enumerate() {
        let mut v: Vec<i32> = seen.iter().map(|p| p[c]).collect();
        v.sort_unstable();
        *m = v[v.len() / 2];
    }
    let (lo, hi) = (*mid.iter().min().unwrap_or(&0), *mid.iter().max().unwrap_or(&0));
    let close = seen.iter().filter(|p| (0..3).all(|c| (p[c] - mid[c]).abs() < 45)).count();
    // "PROTECTED", "SAVED BY"… come on the blue plates of the player's own team.
    let own_team = mid[0] > mid[2] + 50 && mid[1] > mid[2] + 50;
    !own_team && hi >= 110 && (hi - lo) * 2 >= hi && close * 10 >= seen.len() * 8
}

/// Checks word boundaries around `needle` inside `haystack` so short tokens like
/// "ace" never match "interface", "espace", "place", or "surface".
fn has_whole_phrase(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let bytes = haystack.as_bytes();
    let mut offset = 0;
    while let Some(pos) = haystack[offset..].find(needle) {
        let start = offset + pos;
        let end = start + needle.len();
        let left_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let right_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if left_ok && right_ok {
            return true;
        }
        offset = start + 1;
        while offset < bytes.len() && !haystack.is_char_boundary(offset) {
            offset += 1;
        }
    }
    false
}

/// Rejects menus, buy phases, scoreboards, and death screens that cause OCR spam.
fn is_false_positive_context(norm: &str) -> bool {
    const REJECT_PHRASES: &[&str] = &[
        "elimine par",
        "eliminated by",
        "killed by",
        "tue par",
        "vous avez ete elimine",
        "you were eliminated",
        "achat en cours",
        "buy phase",
        "parametres",
        "settings",
        "boutique",
        "carriere",
        "passe de combat",
        "battle pass",
        "tableau des scores",
        "scoreboard",
        "eliminations:",
        "eliminations :",
    ];
    REJECT_PHRASES.iter().any(|p| norm.contains(p))
}

pub fn match_highlight_keyword(game_name: &str, ocr_text: &str) -> Option<String> {
    let norm = normalize_for_match(ocr_text);
    if is_false_positive_context(&norm) {
        return None;
    }

    let game_lower = game_name.to_ascii_lowercase();

    let rules: &[(&str, &str)] = if game_lower.contains("overwatch") {
        // Strict highlight banners only (never generic single-kill/menu "éliminé")
        &[
            ("action de la partie", "POTG"),
            ("play of the game", "POTG"),
            ("elimination d'equipe", "Team Kill"),
            ("team kill", "Team Kill"),
            ("quintuple", "Quintuple Kill"),
            ("quadruple", "Quadruple Kill"),
            ("triple frag", "Triple Kill"),
            ("triple elimination", "Triple Kill"),
            ("triple kill", "Triple Kill"),
            ("double frag", "Double Kill"),
            ("double elimination", "Double Kill"),
            ("double kill", "Double Kill"),
        ]
    } else if game_lower.contains("valorant") {
        // Round results (Flawless, Thrifty…) are the team's, not the player's:
        // left out. With the player's name, the kill feed decides anyway.
        &[
            ("quadra", "Quadra Kill"),
            ("triple", "Triple Kill"),
            ("clutch", "Clutch"),
            ("ace", "ACE"),
        ]
    } else if game_lower.contains("apex") {
        &[
            ("escouade eliminee", "Squad Wiped"),
            ("squad wiped", "Squad Wiped"),
            ("leader de frags", "Kill Leader"),
            ("kill leader", "Kill Leader"),
            ("champions de l'arene", "Champion"),
            ("you are the champion", "Champion"),
            ("vous etes les champions", "Champion"),
        ]
    } else if game_lower.contains("the finals") {
        &[
            ("team wiped", "Team Wipe"),
            ("equipe eliminee", "Team Wipe"),
            ("cashout stolen", "Cashout Volé"),
            ("victory", "Victory"),
            ("victoire", "Victory"),
        ]
    } else if game_lower.contains("league of legends") {
        &[
            ("pentakill", "Pentakill"),
            ("penta kill", "Pentakill"),
            ("quadra kill", "Quadra Kill"),
            ("quadruple", "Quadruple"),
            ("triple kill", "Triple Kill"),
            ("double kill", "Double Kill"),
            ("extermination", "ACE"),
            ("ace", "ACE"),
        ]
    } else if game_lower.contains("rocket league") {
        // Only the player's own stat pop-ups, in full: "aerial" alone is also a
        // menu / training word, and "goal" shows for every goal in the match.
        &[
            ("arret epique", "Arrêt Épique"),
            ("epic save", "Epic Save"),
            ("coup du chapeau", "Hat Trick"),
            ("hat trick", "Hat Trick"),
            ("but aerien", "But Aérien"),
            ("aerial goal", "Aerial Goal"),
            ("bicycle goal", "Bicycle Goal"),
        ]
    } else if game_lower.contains("fortnite") {
        &[
            ("victoire royale", "Victoire Royale"),
            ("victory royale", "Victory Royale"),
        ]
    } else {
        // Any other game: only long, unambiguous banners. Single words like
        // "ace" or "clutch" turn up in player names, item names and menus
        // (Roblox Rivals, other shooters) and made fake clips.
        &[
            ("action de la partie", "POTG"),
            ("play of the game", "POTG"),
            ("victoire royale", "Victoire Royale"),
            ("victory royale", "Victory Royale"),
            ("pentakill", "Pentakill"),
            ("penta kill", "Pentakill"),
            ("quadra kill", "Quadra Kill"),
            ("triple kill", "Triple Kill"),
            ("great enemy felled", "Boss Vaincu"),
            ("legend felled", "Boss Vaincu"),
            ("demigod felled", "Boss Vaincu"),
            ("ennemi majeur abattu", "Boss Vaincu"),
            ("legende abattue", "Boss Vaincu"),
        ]
    };

    for (needle, label) in rules {
        // Punctuated banners ("but !", "goal!") or single/multi-word phrases
        let matched = if needle.ends_with('!') {
            norm.contains(needle)
        } else {
            has_whole_phrase(&norm, needle)
        };
        if matched {
            return Some((*label).to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_highlight_keywords_multigame() {
        assert_eq!(
            match_highlight_keyword("Overwatch 2", "ACTION DE LA PARTIE · TRIPLE ÉLIMINATION"),
            Some("POTG".to_string())
        );
        assert_eq!(
            match_highlight_keyword("Overwatch 2", "QUADRUPLE FRAG!"),
            Some("Quadruple Kill".to_string())
        );
        assert_eq!(match_highlight_keyword("Valorant", "MANCHE IMPECCABLE"), None);
        assert_eq!(
            match_highlight_keyword("Valorant", "CLUTCH"),
            Some("Clutch".to_string())
        );
        assert_eq!(
            match_highlight_keyword("Valorant", "ACE !"),
            Some("ACE".to_string())
        );
        assert_eq!(
            match_highlight_keyword("Apex Legends", "ESCOUADE ÉLIMINÉE"),
            Some("Squad Wiped".to_string())
        );
        assert_eq!(
            match_highlight_keyword("Rocket League", "ARRÊT ÉPIQUE"),
            Some("Arrêt Épique".to_string())
        );
        assert_eq!(
            match_highlight_keyword("Fortnite", "VICTOIRE ROYALE"),
            Some("Victoire Royale".to_string())
        );
        assert_eq!(
            match_highlight_keyword("Elden Ring", "GREAT ENEMY FELLED"),
            Some("Boss Vaincu".to_string())
        );
    }

    #[test]
    fn single_words_never_clip_unknown_games_or_rocket_league_menus() {
        assert_eq!(match_highlight_keyword("Roblox", "ACE"), None);
        assert_eq!(match_highlight_keyword("RIVALS", "Clutch Ace_Gamer99 joined"), None);
        assert_eq!(match_highlight_keyword("Rocket League", "AERIAL TRAINING"), None);
        assert_eq!(match_highlight_keyword("Rocket League", "AERIAL GOAL"), Some("Aerial Goal".to_string()));
        assert_eq!(match_highlight_keyword("Roblox", "TRIPLE KILL"), Some("Triple Kill".to_string()));
    }

    #[test]
    fn overwatch_elimination_popups_name_the_victims() {
        assert_eq!(elimination_victims("ELIMINATED GENJIMAIN"), vec!["genjimain".to_string()]);
        assert_eq!(elimination_victims("ÉLIMINATION Ana42 ÉLIMINATION Rein"), vec!["ana42".to_string(), "rein".to_string()]);
        assert!(elimination_victims("YOU WERE ELIMINATED BY Widow").is_empty());
        assert!(elimination_victims("Vous avez été éliminé par Tracer").is_empty());
        // Apex: a knock names the victim, its finish names them again (one kill).
        assert_eq!(elimination_victims("KNOCKED DOWN Wraith42"), vec!["wraith42".to_string()]);
        assert!(has_elimination_popups("THE FINALS") && has_elimination_popups("Apex Legends"));
        assert!(!has_elimination_popups("Valorant"));
    }

    #[test]
    fn the_overwatch_waiting_map_is_not_a_match() {
        assert!(overwatch_skirmish("COMPETITIVE: ROLE QUEUE 5:02 0.0 SKIRMISH"));
        assert!(overwatch_skirmish("0,0 ESCARMOUCHE"));
        assert!(!overwatch_skirmish("0 33% A 79% 0 CONTESTED OVERTIME"));
        assert!(!overwatch_skirmish("2 ESCORTEZ LE CONVOI 98.56m"));
    }

    #[test]
    fn overwatch_replays_and_end_screens_are_not_the_player() {
        // As read by OCR on real recordings.
        for text in [
            "\"PUYEZ POUR CAPTIJRER LXTON DE LA PAnE APPUYER SUR F10 POUR RETOURNER DANS LA FILE D'ATTENTE",
            "\"puyEz WR F9 POUR CAPWRER DE PARTE APPUYER SUR FIO POUR RETOURNER DANS LA D'ATTENTE",
            "VICTOIRE FIN DE LA PARTIE DANS : DUREEDELAPARTIE: 20:28 10 QUITTER LA PARTIE",
            "PRESS F10 TO RETURN TO QUEUE",
        ] {
            assert!(overwatch_not_playing(text), "{text}");
        }
        assert!(!overwatch_not_playing("2 ESCORTEZ LE CONVOI 98.56m"));
        assert!(!overwatch_not_playing(""));
        assert!(elimination_victims("[PSICOPW 28 ELIMINATIONS ELIMINATIONS VOTER JOUEURS").is_empty());
    }

    #[test]
    fn test_rejects_false_positives_and_deaths() {
        // "ace" substring inside words must NEVER trigger
        assert_eq!(match_highlight_keyword("Valorant", "interface utilisateur"), None);
        assert_eq!(match_highlight_keyword("Valorant", "espace libre · surface"), None);
        assert_eq!(match_highlight_keyword("Valorant", "Place du marchand"), None);
        // Death screens and scoreboards must NEVER trigger
        assert_eq!(match_highlight_keyword("Overwatch 2", "ÉLIMINÉ PAR GENJI"), None);
        assert_eq!(match_highlight_keyword("Overwatch 2", "Eliminated by Widowmaker"), None);
        assert_eq!(match_highlight_keyword("Overwatch 2", "Éliminations: 12 · Triple kill"), None);
        // Buy phase / menus must NEVER trigger
        assert_eq!(match_highlight_keyword("Valorant", "Achat en cours 0:18 · ACE"), None);
        assert_eq!(match_highlight_keyword("Overwatch 2", "Éliminé Hanzo"), None);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn test_winrt_ocr_engine_initializes() {
        assert!(super::new_engine().is_ok());
    }

    /// Another thread closes COM while the OCR engine is in use, as
    /// WinVerifyTrust does. It used to crash the whole program.
    #[cfg(target_os = "windows")]
    #[test]
    fn the_engine_survives_another_thread_closing_com() {
        use std::sync::mpsc;
        use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
        let (opened, is_open) = mpsc::channel();
        let (close, must_close) = mpsc::channel::<()>();
        let other = std::thread::spawn(move || unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).unwrap();
            opened.send(()).unwrap();
            let _ = must_close.recv();
            CoUninitialize();
        });
        is_open.recv().unwrap();
        let engine = super::new_engine().unwrap();
        drop(close);
        other.join().unwrap();
        assert!(engine.RecognizerLanguage().is_ok());
        assert!(super::new_engine().is_ok());
    }
}

#[cfg(all(test, target_os = "windows"))]
mod bench {
    /// `KURO_OCR_DIR=<folder of png> cargo test --release -- --ignored ocr_speed --nocapture`
    /// `KURO_OCR_TS=<segment.ts> cargo test --release -- --ignored scan_cost --nocapture`
    #[test]
    #[ignore]
    fn scan_cost() {
        let Ok(ts) = std::env::var("KURO_OCR_TS") else { return };
        let out = std::env::temp_dir().join("kuro_scan_cost");
        let t = std::time::Instant::now();
        let frames = super::extract_scan_frames(std::path::Path::new(&ts), &out, "VALORANT", true);
        let extract = t.elapsed();
        let images: Vec<_> = frames.hud.iter().chain(frames.feed.iter().flatten()).collect();
        let t = std::time::Instant::now();
        for p in &images {
            let _ = super::ocr_image_words(p);
        }
        println!("SCAN {} hud + {} feed images; extract {:?}, OCR {:?}", frames.hud.len(), frames.feed.iter().flatten().count(), extract, t.elapsed());
        let _ = std::fs::remove_dir_all(out);
    }

    /// What Kuro reads on an Overwatch recording:
    /// `KURO_OW_CLIP=<clip.mp4> cargo test -- --ignored overwatch_clip --nocapture`
    #[cfg(target_os = "windows")]
    #[test]
    #[ignore]
    fn overwatch_clip() {
        use crate::screen_probe::{contrast_gray, Bgra};
        let Ok(clip) = std::env::var("KURO_OW_CLIP") else { return };
        for (name, (x, y, w, h)) in [
            ("top", super::OVERWATCH_TOP),
            ("map", super::OVERWATCH_WAITING[0]),
            ("queue", super::OVERWATCH_WAITING[1]),
            ("plates", super::OVERWATCH_PLATES),
        ] {
            let (x, y) = ((x * 1920.0) as u32, (y * 1080.0) as u32);
            let (w, h) = ((w * 1920.0) as u32 & !1, (h * 1080.0) as u32 & !1);
            let out = std::process::Command::new("ffmpeg")
                .args(["-v", "error", "-i", &clip, "-vf", &format!("fps=2,crop={w}:{h}:{x}:{y}"), "-f", "rawvideo", "-pix_fmt", "bgra", "-"])
                .output()
                .unwrap();
            for (i, px) in out.stdout.chunks_exact((w * h * 4) as usize).enumerate() {
                let t = std::time::Instant::now();
                let img = Bgra { w, h, px: px.to_vec() };
                let seen = if name == "top" {
                    {
                        let text = super::ocr_gray_text(&contrast_gray(&img, true)).unwrap_or_default();
                        format!("not playing {} | {text}", super::overwatch_not_playing(&text))
                    }
                } else if name != "plates" {
                    let text = super::overwatch_small_print(&img);
                    format!("skirmish {} | {text}", super::overwatch_skirmish(&text))
                } else {
                    format!("{:?} / {:?}", super::overwatch_plates(&img), super::ocr_gray_text(&contrast_gray(&img, false)))
                };
                println!("{name} {:>4}s {:>3}ms | {seen}", i as f32 / 2.0, t.elapsed().as_millis());
            }
        }
    }

    /// The in-memory Gray8 path reads the same words as the file path:
    /// `KURO_OCR_PNG=<image.png> cargo test -- --ignored gray_matches_file --nocapture`
    #[test]
    #[ignore]
    fn gray_matches_file() {
        use windows::Graphics::Imaging::{BitmapDecoder, BitmapPixelFormat, SoftwareBitmap};
        use windows::Storage::Streams::{Buffer, DataReader};
        use windows::Storage::{FileAccessMode, StorageFile};
        let Ok(png) = std::env::var("KURO_OCR_PNG") else { return };
        let file = StorageFile::GetFileFromPathAsync(&windows::core::HSTRING::from(png.as_str())).unwrap().get().unwrap();
        let stream = file.OpenAsync(FileAccessMode::Read).unwrap().get().unwrap();
        let decoder = BitmapDecoder::CreateAsync(&stream).unwrap().get().unwrap();
        let bmp = decoder.GetSoftwareBitmapAsync().unwrap().get().unwrap();
        let gray = SoftwareBitmap::Convert(&bmp, BitmapPixelFormat::Gray8).unwrap();
        let (w, h) = (gray.PixelWidth().unwrap() as u32, gray.PixelHeight().unwrap() as u32);
        let buf = Buffer::Create(w * h).unwrap();
        gray.CopyToBuffer(&buf).unwrap();
        let reader = DataReader::FromBuffer(&buf).unwrap();
        let mut px = vec![0u8; (w * h) as usize];
        reader.ReadBytes(&mut px).unwrap();
        let img = crate::screen_probe::Gray { w, h, px };
        let t = std::time::Instant::now();
        let mem = super::ocr_gray_words(&img);
        let mem_ms = t.elapsed();
        let file = super::ocr_image_words(std::path::Path::new(&png));
        println!(
            "GRAY {}x{}: memory {} words in {:?} | file {} words | same text: {}",
            w,
            h,
            mem.len(),
            mem_ms,
            file.len(),
            mem.iter().map(|x| x.text.as_str()).collect::<Vec<_>>() == file.iter().map(|x| x.text.as_str()).collect::<Vec<_>>()
        );
    }

    #[test]
    #[ignore]
    fn ocr_speed() {
        let Ok(dir) = std::env::var("KURO_OCR_DIR") else { return };
        let files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "png")).collect();
        let t = std::time::Instant::now();
        for f in &files {
            let t1 = std::time::Instant::now();
            let n = super::ocr_image_words(f).len();
            println!("OCR {:?}: {:?} ({n} words)", f.file_name().unwrap(), t1.elapsed());
        }
        let el = t.elapsed();
        println!("OCR {} images: {:?} total, {:?} each", files.len(), el, el / files.len().max(1) as u32);
    }
}
