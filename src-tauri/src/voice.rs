//! Offline voice commands: "Kuro, clip", "Kuro, lance Overwatch"…
//!
//! Windows' own speech recognizer with a fixed grammar (SRGS): it only
//! listens for Kuro's phrases, runs on the PC and sends no audio anywhere.
//! Every phrase starts with "Kuro" so normal talk in voice chat never
//! triggers anything.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use tauri::{AppHandle, Emitter};

#[derive(Clone, Debug, PartialEq)]
pub enum VoiceCommand {
    Clip,
    Screenshot,
    Bookmark,
    Show,
    /// Library id of the game.
    Launch(String),
}

/// Bumped to stop the running listener (turned off, or restarted).
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// Starts or stops listening.
pub fn apply(app: &AppHandle, enabled: bool) {
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    if !enabled {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        #[cfg(target_os = "windows")]
        if let Err(e) = listen(&app, generation) {
            crate::capture::record_engine_event(crate::tr!("Commandes vocales : {e}", "Voice commands: {e}"));
            let _ = app.emit("voice-status", e);
        }
        #[cfg(not(target_os = "windows"))]
        let _ = (&app, generation);
    });
}

/// How a game name is said: no ™/®, punctuation or symbols the recognizer can't voice.
pub fn spoken_name(name: &str, fr: bool) -> String {
    let mut s = String::new();
    for c in name.chars() {
        match c {
            '&' => s.push_str(if fr { " et " } else { " and " }),
            '+' => s.push_str(" plus "),
            c if c.is_alphanumeric() || c == '\'' => s.extend(c.to_lowercase()),
            _ => s.push(' '),
        }
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "Kuro" is in no language's dictionary, so the recognizer guesses how it is
/// said. These spellings cover the ways players say it.
const WAKE: &[&str] = &["kuro", "kuroh", "kouro", "couro", "curo", "coo ro"];
/// Said before it by habit.
const WAKE_PREFIX: &[&str] = &["hey", "ok"];

/// The commands without a game, said after "Kuro".
pub fn commands(fr: bool) -> Vec<(&'static str, VoiceCommand)> {
    use VoiceCommand::*;
    // English everywhere: players say "Kuro clip that" to a French recognizer
    // as often as "Kuro clippe ça". The other way round only adds words an
    // English recognizer can't pronounce and mistakes for the real ones.
    let mut out = vec![
        ("clip", Clip),
        ("clip that", Clip),
        ("clip this", Clip),
        ("clip it", Clip),
        ("save that", Clip),
        ("save the clip", Clip),
        ("screenshot", Screenshot),
        ("take a screenshot", Screenshot),
        ("bookmark", Bookmark),
        ("bookmark that", Bookmark),
        ("mark that", Bookmark),
        ("open", Show),
        ("show yourself", Show),
    ];
    if fr {
        out.extend([
            ("clippe", Clip),
            ("clippe ça", Clip),
            ("clip ça", Clip),
            ("enregistre", Clip),
            ("enregistre ça", Clip),
            ("sauvegarde", Clip),
            ("capture d'écran", Screenshot),
            ("photo", Screenshot),
            ("marqueur", Bookmark),
            ("marque ça", Bookmark),
            ("ouvre toi", Show),
            ("affiche toi", Show),
        ]);
    }
    out
}

fn launch_verbs(fr: bool) -> &'static [&'static str] {
    if fr {
        &["lance", "ouvre le jeu", "joue à", "launch", "play", "start"]
    } else {
        &["launch", "play", "start"]
    }
}

/// How each game can be called: "Overwatch 2", but also "Overwatch"; "Call of
/// Duty: Black Ops 6" and "Call of Duty".
pub fn game_names(fr: bool, games: &[(String, String)]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (id, name) in games {
        let full = spoken_name(name, fr);
        let short = name.split([':', '-', '–', '(', '|']).next().map(|s| spoken_name(s, fr)).unwrap_or_default();
        let bare = full.strip_suffix(|c: char| c.is_ascii_digit()).map(str::trim_end).filter(|s| s.chars().count() >= 4).unwrap_or("").to_string();
        for n in [full, short, bare] {
            if (2..=48).contains(&n.chars().count()) && !out.iter().any(|(p, _)| *p == n) {
                out.push((n, id.clone()));
            }
        }
    }
    out
}

/// What a recognized phrase asks for: `None` when it is not one of Kuro's.
pub fn understand(text: &str, fr: bool, names: &HashMap<String, String>) -> Option<VoiceCommand> {
    let text = text.trim().to_lowercase();
    let mut rest = text.as_str();
    let after = |s: &str, word: &str| s.strip_prefix(word).and_then(|r| r.strip_prefix(' ')).map(|r| r.trim_start().len());
    if let Some(left) = WAKE_PREFIX.iter().find_map(|p| after(rest, p)) {
        rest = &rest[rest.len() - left..];
    }
    let left = WAKE.iter().find_map(|w| after(rest, w))?;
    rest = &rest[rest.len() - left..];
    if let Some((_, cmd)) = commands(fr).into_iter().find(|(p, _)| *p == rest) {
        return Some(cmd);
    }
    let left = launch_verbs(fr).iter().find_map(|v| after(rest, v))?;
    names.get(&rest[rest.len() - left..]).map(|id| VoiceCommand::Launch(id.clone()))
}

/// Whether to act on a phrase the recognizer is unsure of (`raw`: 0 to 1).
/// A clip or a bookmark too many does no harm, a missed one is lost; a game
/// must never start because of something said in voice chat.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn accept(cmd: &VoiceCommand, sure: bool, raw: f64) -> bool {
    sure || (raw >= 0.35 && matches!(cmd, VoiceCommand::Clip | VoiceCommand::Screenshot | VoiceCommand::Bookmark))
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// SRGS grammar: "Kuro", then each of `parts` in turn (one phrase of each).
/// Built from lists instead of every full phrase: 400 games are 1,000 names,
/// not 6,000 phrases that drown "clip that".
pub fn grammar_xml(lang_tag: &str, parts: &[Vec<String>]) -> String {
    let one_of = |phrases: &[String]| {
        let items: String = phrases.iter().map(|p| format!("        <item>{}</item>\n", xml_escape(p))).collect();
        format!("      <one-of>\n{items}      </one-of>\n")
    };
    let owned = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let body: String = parts.iter().map(|p| one_of(p)).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<grammar version=\"1.0\" xml:lang=\"{lang_tag}\" root=\"command\" xmlns=\"http://www.w3.org/2001/06/grammar\">\n  <rule id=\"command\" scope=\"public\">\n      <item repeat=\"0-1\">\n{}      </item>\n{}{body}  </rule>\n</grammar>\n",
        one_of(&owned(WAKE_PREFIX)),
        one_of(&owned(WAKE)),
    )
}

/// The two grammars: Kuro's own commands, and starting a game (None without games).
pub fn grammars(lang_tag: &str, fr: bool, names: &[(String, String)]) -> (String, Option<String>) {
    let owned = |list: Vec<&str>| list.into_iter().map(str::to_string).collect::<Vec<_>>();
    let own = grammar_xml(lang_tag, &[owned(commands(fr).into_iter().map(|(p, _)| p).collect())]);
    let launch = (!names.is_empty())
        .then(|| grammar_xml(lang_tag, &[owned(launch_verbs(fr).to_vec()), names.iter().map(|(n, _)| n.clone()).collect()]));
    (own, launch)
}

/// The icon in the corner of the screen as soon as a command is understood:
/// saving a clip takes a few seconds, and silence reads as "not heard". The
/// other commands answer at once, and this must not be on a screenshot.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn acknowledge(app: &AppHandle, cmd: &VoiceCommand, text: &str) {
    if !matches!(cmd, VoiceCommand::Clip | VoiceCommand::Launch(_)) {
        return;
    }
    let heard = crate::i18n::pick(["Commande reçue", "Heard you", "Te he oído", "Verstanden", "Usłyszano"]);
    crate::overlay::show_overlay_notification(app, "voice", heard.to_string(), format!("“{}”", text.trim()));
}

/// `said_at`: when the player started talking, the moment a bookmark is for.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn run(app: &AppHandle, cmd: VoiceCommand, said_at: SystemTime) {
    use crate::overlay::show_overlay_notification as notify;
    let app = app.clone();
    std::thread::spawn(move || match cmd {
        VoiceCommand::Clip => match crate::capture::save_replay_clip(&app) {
            Ok(item) => {
                if load_sound(&app) {
                    crate::overlay::play_chime("clip");
                }
                notify(&app, "clip", crate::tr!("Clip sauvegardé", "Clip saved"), item.game_name.clone().unwrap_or_else(|| item.filename.clone()));
                let _ = app.emit("capture-created", item);
            }
            Err(e) => notify(&app, "error", crate::tr!("Clip impossible", "Couldn't save the clip"), e),
        },
        VoiceCommand::Screenshot => match crate::capture::take_screenshot(&app) {
            Ok(item) => {
                if load_sound(&app) {
                    crate::overlay::play_chime("screenshot");
                }
                notify(&app, "screenshot", crate::tr!("Capture d'écran enregistrée", "Screenshot saved"), item.filename.clone());
                let _ = app.emit("capture-created", item);
            }
            Err(e) => notify(&app, "error", crate::tr!("Capture impossible", "Couldn't take the screenshot"), e),
        },
        VoiceCommand::Bookmark => {
            crate::capture::add_timeline_bookmark_at(&app, Some(crate::tr!("Marqueur vocal", "Voice bookmark")), "bookmark", said_at)
        }
        VoiceCommand::Show => crate::tray::show_main(&app),
        VoiceCommand::Launch(id) => {
            let Some(game) = crate::commands::get_games_cached(&app).into_iter().find(|g| g.id == id) else { return };
            let name = game.name.clone();
            match crate::commands::launch_game(app.clone(), game.id, game.source, game.exe_path) {
                Ok(()) => notify(&app, "autoclip", crate::tr!("Lancement", "Launching"), name),
                Err(e) => notify(&app, "error", crate::tr!("Lancement impossible", "Couldn't launch"), e),
            }
        }
    });
}

/// Windows' clock (100 ns steps since 1601), when it is a moment of the last seconds.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn from_windows_time(ticks: i64) -> Option<SystemTime> {
    let unix = u64::try_from(ticks.checked_sub(116_444_736_000_000_000)?).ok()?;
    let at = SystemTime::UNIX_EPOCH + Duration::from_nanos(unix.checked_mul(100)?);
    at.elapsed().is_ok_and(|age| age < Duration::from_secs(15)).then_some(at)
}

#[cfg(target_os = "windows")]
fn listen(app: &AppHandle, generation: u64) -> Result<(), String> {
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use tauri::Manager;
    use windows::core::HSTRING;
    use windows::Foundation::{TimeSpan, TypedEventHandler};
    use windows::Globalization::Language;
    use windows::Media::SpeechRecognition::{
        SpeechContinuousRecognitionCompletedEventArgs, SpeechContinuousRecognitionResultGeneratedEventArgs,
        SpeechContinuousRecognitionSession, SpeechRecognitionConfidence, SpeechRecognitionConstraintProbability,
        SpeechRecognitionGrammarFileConstraint, SpeechRecognitionResultStatus, SpeechRecognizer,
    };
    use windows::Storage::StorageFile;

    let err = |e: windows::core::Error| e.message().to_string();
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
    }

    // The UI language when Windows has its speech pack, else Windows' own.
    let wanted = if crate::i18n::is_french() { "fr" } else { "en" };
    let supported = SpeechRecognizer::SupportedGrammarLanguages().map_err(err)?;
    let mut lang = None;
    for l in &supported {
        if l.LanguageTag().map(|t| t.to_string().to_ascii_lowercase().starts_with(wanted)).unwrap_or(false) {
            lang = Some(l);
            break;
        }
    }
    let lang: Language = match lang {
        Some(l) => l,
        None => SpeechRecognizer::SystemSpeechLanguage().map_err(|_| {
            crate::tr!(
                "aucune reconnaissance vocale Windows installée (Paramètres > Heure et langue > Voix)",
                "no Windows speech recognition installed (Settings > Time & language > Speech)"
            )
        })?,
    };
    let tag = lang.LanguageTag().map_err(err)?.to_string();
    let fr = tag.to_ascii_lowercase().starts_with("fr");

    let games: Vec<(String, String)> = crate::commands::get_games_cached(app).into_iter().map(|g| (g.id, g.name)).take(400).collect();
    let names = game_names(fr, &games);
    let (own, launch) = grammars(&tag, fr, &names);
    let names: Arc<HashMap<String, String>> = Arc::new(names.into_iter().collect());
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("voice");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let recognizer = SpeechRecognizer::Create(&lang).map_err(err)?;
    for (file_name, xml, likely) in [("commands.xml", Some(own), true), ("games.xml", launch, false)] {
        let Some(xml) = xml else { continue };
        let path = dir.join(file_name);
        std::fs::write(&path, xml).map_err(|e| e.to_string())?;
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.to_string_lossy().as_ref())).map_err(err)?.get().map_err(err)?;
        let grammar = SpeechRecognitionGrammarFileConstraint::Create(&file).map_err(err)?;
        if likely {
            let _ = grammar.SetProbability(SpeechRecognitionConstraintProbability::Max);
        }
        recognizer.Constraints().map_err(err)?.Append(&grammar).map_err(err)?;
    }
    // "Kuro… clip that": a breath after the name must not end the phrase.
    if let Ok(timeouts) = recognizer.Timeouts() {
        let _ = timeouts.SetEndSilenceTimeout(TimeSpan { Duration: 700 * 10_000 });
    }
    let compiled = recognizer.CompileConstraintsAsync().map_err(err)?.get().map_err(err)?;
    if compiled.Status().map_err(err)? != SpeechRecognitionResultStatus::Success {
        return Err(crate::tr!("grammaire refusée ({:?})", "grammar rejected ({:?})", compiled.Status()));
    }

    let session: SpeechContinuousRecognitionSession = recognizer.ContinuousRecognitionSession().map_err(err)?;
    // Keep listening through long silences (a whole match).
    let _ = session.SetAutoStopSilenceTimeout(TimeSpan { Duration: 10 * 3600 * 10_000_000 });
    let handler_app = app.clone();
    session
        .ResultGenerated(&TypedEventHandler::<SpeechContinuousRecognitionSession, SpeechContinuousRecognitionResultGeneratedEventArgs>::new(
            move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let result = args.Result()?;
                let sure = matches!(result.Confidence()?, SpeechRecognitionConfidence::High | SpeechRecognitionConfidence::Medium);
                let raw = result.RawConfidence().unwrap_or(0.0);
                let text = result.Text()?.to_string();
                let Some(cmd) = understand(&text, fr, &names) else { return Ok(()) };
                if !accept(&cmd, sure, raw) {
                    crate::capture::record_engine_event(crate::tr!(
                        "Commande vocale incertaine, ignorée : « {text} » ({:.0} %)",
                        "Unsure voice command, ignored: \"{text}\" ({:.0}%)",
                        raw * 100.0
                    ));
                    return Ok(());
                }
                let said_at = result.PhraseStartTime().ok().and_then(|t| from_windows_time(t.UniversalTime)).unwrap_or_else(SystemTime::now);
                acknowledge(&handler_app, &cmd, &text);
                run(&handler_app, cmd, said_at);
                Ok(())
            },
        ))
        .map_err(err)?;
    let stopped = Arc::new(AtomicBool::new(false));
    let stopped_flag = stopped.clone();
    session
        .Completed(&TypedEventHandler::<SpeechContinuousRecognitionSession, SpeechContinuousRecognitionCompletedEventArgs>::new(
            move |_, _| {
                stopped_flag.store(true, Ordering::SeqCst);
                Ok(())
            },
        ))
        .map_err(err)?;
    session.StartAsync().map_err(err)?.get().map_err(err)?;
    let _ = app.emit("voice-status", "listening");

    loop {
        std::thread::sleep(Duration::from_millis(300));
        if GENERATION.load(Ordering::SeqCst) != generation {
            let _ = session.StopAsync().and_then(|a| a.get());
            return Ok(());
        }
        // Stopped on its own (audio device change, long silence): listen again,
        // for as long as it takes. A headset can be away for a minute.
        if stopped.swap(false, Ordering::SeqCst) && session.StartAsync().and_then(|a| a.get()).is_err() {
            stopped.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_secs(2));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn games() -> Vec<(String, String)> {
        [("2357570", "Overwatch® 2"), ("1938090", "Call of Duty®: Black Ops 6"), ("riot_valorant", "VALORANT")]
            .map(|(id, name)| (id.to_string(), name.to_string()))
            .to_vec()
    }

    #[test]
    fn understands_commands_and_games() {
        let names: HashMap<String, String> = game_names(true, &games()).into_iter().collect();
        let fr = |t: &str| understand(t, true, &names);
        assert_eq!(fr("kuro clip"), Some(VoiceCommand::Clip));
        assert_eq!(fr("Hey Kuro clip that"), Some(VoiceCommand::Clip));
        assert_eq!(fr("couro clippe ça"), Some(VoiceCommand::Clip));
        assert_eq!(fr("coo ro bookmark"), Some(VoiceCommand::Bookmark));
        assert_eq!(fr("kuro lance overwatch 2"), Some(VoiceCommand::Launch("2357570".into())));
        assert_eq!(fr("kuro lance overwatch"), Some(VoiceCommand::Launch("2357570".into())));
        assert_eq!(fr("kuro lance call of duty"), Some(VoiceCommand::Launch("1938090".into())));
        assert_eq!(fr("kuro joue à valorant"), Some(VoiceCommand::Launch("riot_valorant".into())));
        assert_eq!(fr("clip that"), None);
        assert_eq!(fr("kuro"), None);
        assert_eq!(understand("kuro launch valorant", false, &names), Some(VoiceCommand::Launch("riot_valorant".into())));
        assert_eq!(understand("kuro clippe ça", false, &names), None);
        assert_eq!(spoken_name("Tom Clancy's Rainbow Six® Siege", false), "tom clancy's rainbow six siege");
    }

    #[test]
    fn every_phrase_of_the_grammar_is_understood() {
        for fr in [true, false] {
            let names: HashMap<String, String> = game_names(fr, &games()).into_iter().collect();
            for wake in WAKE {
                for (phrase, cmd) in commands(fr) {
                    assert_eq!(understand(&format!("{wake} {phrase}"), fr, &names), Some(cmd.clone()), "{wake} {phrase}");
                }
                for verb in launch_verbs(fr) {
                    for (name, id) in &names {
                        let said = format!("ok {wake} {verb} {name}");
                        assert_eq!(understand(&said, fr, &names), Some(VoiceCommand::Launch(id.clone())), "{said}");
                    }
                }
            }
        }
    }

    #[test]
    fn grammars_hold_lists_not_every_phrase() {
        let (own, launch) = grammars("fr-FR", true, &game_names(true, &games()));
        assert!(own.contains("<item>capture d&apos;écran</item>"));
        let launch = launch.unwrap();
        assert_eq!(launch.matches("<item>valorant</item>").count(), 1);
        assert_eq!(launch.matches("<one-of>").count(), 4);
        assert!(grammars("en-US", false, &[]).1.is_none());
    }

    #[test]
    fn unsure_phrases_never_start_a_game() {
        assert!(accept(&VoiceCommand::Clip, false, 0.5));
        assert!(!accept(&VoiceCommand::Clip, false, 0.2));
        assert!(!accept(&VoiceCommand::Launch("x".into()), false, 0.9));
        assert!(accept(&VoiceCommand::Launch("x".into()), true, 0.0));
    }

    #[test]
    fn windows_time_is_only_trusted_when_recent() {
        let ticks = |t: SystemTime| 116_444_736_000_000_000 + (t.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos() / 100) as i64;
        let said = SystemTime::now() - Duration::from_secs(2);
        let back = from_windows_time(ticks(said)).unwrap();
        assert!(back.duration_since(said).unwrap_or_else(|e| e.duration()) < Duration::from_millis(1));
        assert_eq!(from_windows_time(ticks(said - Duration::from_secs(60))), None);
        assert_eq!(from_windows_time(0), None);
    }
}

#[cfg(all(test, target_os = "windows"))]
mod live {
    /// Compiles Kuro's grammar with this PC's Windows speech recognizer
    /// (no microphone needed): `cargo test -- --ignored voice_grammar_compiles --nocapture`
    #[test]
    #[ignore]
    fn voice_grammar_compiles() {
        use windows::core::HSTRING;
        use windows::Media::SpeechRecognition::{SpeechRecognitionGrammarFileConstraint, SpeechRecognizer};
        use windows::Storage::StorageFile;
        let lang = SpeechRecognizer::SystemSpeechLanguage().unwrap();
        let tag = lang.LanguageTag().unwrap().to_string();
        let games = vec![("1".to_string(), "Overwatch® 2".to_string()), ("2".to_string(), "VALORANT".to_string())];
        let fr = tag.starts_with("fr");
        let names = super::game_names(fr, &games);
        let (own, launch) = super::grammars(&tag, fr, &names);
        let rec = SpeechRecognizer::Create(&lang).unwrap();
        for (i, xml) in [own, launch.unwrap()].into_iter().enumerate() {
            let path = std::env::temp_dir().join(format!("kuro_voice_test_{i}.xml"));
            std::fs::write(&path, xml).unwrap();
            let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.to_string_lossy().as_ref())).unwrap().get().unwrap();
            rec.Constraints().unwrap().Append(&SpeechRecognitionGrammarFileConstraint::Create(&file).unwrap()).unwrap();
        }
        let status = rec.CompileConstraintsAsync().unwrap().get().unwrap().Status().unwrap();
        println!("VOICE {tag}: {} game names, compile status {status:?}", names.len());
    }
}

fn load_sound(app: &tauri::AppHandle) -> bool {
    crate::storage::load_settings(app).capture.sound_feedback
}
