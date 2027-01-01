//! Writes the advice of `game_tips.rs` in a game's own settings file, when the
//! player asks for it. Only lines already there are changed, in the style the
//! game used; the file is copied first and every change can be undone.

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::game_tips::Saved;

/// How a settings file is written.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    /// `Name=value`, `Name = "value"`
    Ini,
    /// `"setting.name"  "value"` (Source games)
    Quoted,
    /// `<Name value="x" />` (GTA V)
    Xml,
    /// `name:value` (Minecraft)
    Colons,
    /// `<int name="FramerateCap">240</int>`
    Roblox,
}

impl Format {
    pub fn parse(self, text: &str) -> Saved {
        match self {
            Self::Ini => crate::game_tips::ini(text),
            Self::Quoted => crate::game_tips::quoted(text),
            Self::Xml => crate::game_tips::xml(text),
            Self::Colons => crate::game_tips::colons(text),
            Self::Roblox => crate::game_tips::roblox_xml(text),
        }
    }

    /// Where the value of `key` stands in this line.
    fn value_in(self, line: &str, key: &str) -> Option<Range<usize>> {
        let inside = |from: usize, to: usize| {
            let part = &line[from..to];
            let start = from + (part.len() - part.trim_start().len());
            let value = part.trim();
            let quotes = usize::from(value.len() >= 2 && value.starts_with('"') && value.ends_with('"'));
            start + quotes..start + value.len() - quotes
        };
        let range = match self {
            Self::Ini => {
                let at = line.find('=')?;
                let name = line[..at].trim().rsplit("::").next()?;
                name.eq_ignore_ascii_case(key).then(|| inside(at + 1, line.len()))?
            }
            Self::Colons => {
                let at = line.find(':')?;
                line[..at].trim().eq_ignore_ascii_case(key).then(|| inside(at + 1, line.len()))?
            }
            Self::Quoted => {
                let quotes: Vec<usize> = line.match_indices('"').map(|(i, _)| i).take(4).collect();
                let [a, b, c, d] = quotes[..] else { return None };
                let name = &line[a + 1..b];
                name.strip_prefix("setting.").unwrap_or(name).eq_ignore_ascii_case(key).then_some(c + 1..d)?
            }
            Self::Xml => {
                let tag = line.find('<')? + 1;
                let name = line[tag..].split([' ', '>', '/']).next()?;
                let from = line.find("value=\"")? + "value=\"".len();
                name.eq_ignore_ascii_case(key).then_some(from..from + line[from..].find('"')?)?
            }
            Self::Roblox => {
                let name = line.find("name=\"")? + "name=\"".len();
                let end = name + line[name..].find("\">")?;
                let from = end + 2;
                line[name..end].eq_ignore_ascii_case(key).then_some(from..from + line[from..].find('<')?)?
            }
        };
        Some(range)
    }

    /// The same text with another value for the first `key`, as it is read.
    fn with(self, text: &str, key: &str, value: &str) -> Option<String> {
        let mut at = 0;
        for line in text.split_inclusive('\n') {
            if let Some(range) = self.value_in(line.trim_end_matches(['\r', '\n']), key) {
                return Some(format!("{}{value}{}", &text[..at + range.start], &text[at + range.end..]));
            }
            at += line.len();
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum New {
    Flag(bool),
    Number(u32),
}

impl New {
    /// Written the way the game wrote the value before. None: unknown way.
    fn like(self, old: &str) -> Option<String> {
        let decimals = old.parse::<f32>().ok().map(|_| old.split_once('.').map_or(0, |(_, d)| d.len()));
        match self {
            Self::Number(n) => decimals.map(|d| format!("{:.d$}", n as f32)),
            Self::Flag(on) => match old {
                "True" | "False" => Some(if on { "True" } else { "False" }.into()),
                // Minecraft's clouds: "fast" is a way of being on.
                "true" | "false" | "fast" => Some(on.to_string()),
                "0" | "1" => Some(u8::from(on).to_string()),
                // A quantity: off is none, on could be anything.
                _ => decimals.filter(|_| !on).map(|d| format!("{:.d$}", 0.0)),
            },
        }
    }
}

/// How one piece of advice is written down.
#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Flag,
    /// Place of the word in this list.
    Level(&'static [&'static str]),
    /// "x4" is 4, "off" is 0.
    Samples,
    /// "fps:180". The number is what the game saves for "no limit".
    Fps(u32),
    /// "fps:180" among the limits of the game's own menu.
    FpsAmong(&'static [u32]),
    /// "chunks:12", "%:100"
    Amount,
}

/// Advice, the lines of the file it changes, and how.
pub type Entry = (&'static str, &'static [&'static str], Kind);

impl Kind {
    fn target(self, best: &str) -> Option<New> {
        let amount = || best.split_once(':')?.1.parse::<u32>().ok();
        match self {
            Self::Flag => match best {
                "on" => Some(New::Flag(true)),
                "off" => Some(New::Flag(false)),
                _ => None,
            },
            Self::Level(names) => names.iter().position(|n| *n == best).map(|n| New::Number(n as u32)),
            Self::Samples if best == "off" => Some(New::Number(0)),
            Self::Samples => best.strip_prefix('x')?.parse().ok().map(New::Number),
            Self::Fps(none) if best == "unlimited" => Some(New::Number(none)),
            Self::FpsAmong(menu) if best == "unlimited" => menu.last().map(|n| New::Number(*n)),
            Self::FpsAmong(menu) => {
                let wanted = amount()?;
                menu.iter().find(|n| **n >= wanted).or(menu.last()).map(|n| New::Number(*n))
            }
            Self::Fps(_) | Self::Amount => amount().map(New::Number),
        }
    }
}

/// A settings file, the way it is written, and the advice it can take.
#[derive(Debug, Clone)]
pub struct Source {
    pub path: PathBuf,
    pub format: Format,
    pub table: &'static [Entry],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Edit {
    key: String,
    before: String,
    after: String,
}

/// The lines to change for one piece of advice. Several lines can share it
/// (two kinds of reflections): those already low enough stay.
fn edits(saved: &Saved, entry: &Entry, best: &str) -> Vec<Edit> {
    let (_, keys, kind) = entry;
    let Some(target) = kind.target(best) else { return Vec::new() };
    keys.iter()
        .filter_map(|key| {
            let before = saved.get(*key)?;
            if let (true, New::Number(most)) = (keys.len() > 1, target) {
                if before.parse::<f32>().ok()? <= most as f32 {
                    return None;
                }
            }
            let after = target.like(before)?;
            (after != *before).then(|| Edit { key: key.to_string(), before: before.clone(), after })
        })
        .collect()
}

/// Whether Kuro can write this advice in the game's file.
pub fn can_write(sources: &[(Source, Saved)], id: &str, best: &str) -> bool {
    sources.iter().any(|(source, saved)| source.table.iter().any(|e| e.0 == id && !edits(saved, e, best).is_empty()))
}

/* Files */

#[derive(Debug, Clone, Copy, PartialEq)]
enum Encoding {
    Plain,
    Utf8Mark,
    Utf16,
}

const TOO_BIG: u64 = 4 * 1024 * 1024;

/// None when a byte would be lost by writing it back.
fn decode(bytes: &[u8]) -> Option<(Encoding, String)> {
    match bytes {
        [0xff, 0xfe, rest @ ..] => {
            let words: Vec<u16> = rest.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            (rest.len() % 2 == 0).then(|| String::from_utf16(&words).ok()).flatten().map(|t| (Encoding::Utf16, t))
        }
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8(rest.to_vec()).ok().map(|t| (Encoding::Utf8Mark, t)),
        _ => String::from_utf8(bytes.to_vec()).ok().map(|t| (Encoding::Plain, t)),
    }
}

fn encode(encoding: Encoding, text: &str) -> Vec<u8> {
    match encoding {
        Encoding::Plain => text.as_bytes().to_vec(),
        Encoding::Utf8Mark => [&[0xef, 0xbb, 0xbf], text.as_bytes()].concat(),
        Encoding::Utf16 => [0xff, 0xfe].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect(),
    }
}

fn read(path: &Path) -> Result<(Encoding, String), String> {
    let unreadable = || crate::tr!("Kuro n'arrive pas à lire les réglages du jeu.", "Kuro can't read the game's settings.");
    if std::fs::metadata(path).map_err(|_| unreadable())?.len() > TOO_BIG {
        return Err(unreadable());
    }
    decode(&std::fs::read(path).map_err(|_| unreadable())?).ok_or_else(unreadable)
}

/// All at once: a half-written file would reset the game's settings.
fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let locked = std::fs::metadata(path).is_ok_and(|m| m.permissions().readonly());
    if locked {
        return Err(crate::tr!(
            "Le fichier de réglages de ce jeu est en lecture seule : Kuro n'y touche pas.",
            "This game's settings file is read-only: Kuro leaves it alone."
        ));
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".kuro-tmp");
    let temporary = path.with_file_name(name);
    let done = std::fs::write(&temporary, bytes).and_then(|()| std::fs::rename(&temporary, path));
    done.map_err(|e| {
        let _ = std::fs::remove_file(&temporary);
        crate::tr!("Impossible d'écrire les réglages du jeu : {e}", "Couldn't write the game's settings: {e}")
    })
}

/// Checked afterwards: nothing else than the chosen lines may differ.
fn edited(format: Format, text: &str, edits: &[Edit]) -> Option<String> {
    let mut expected = format.parse(text);
    let mut out = text.to_string();
    for edit in edits {
        out = format.with(&out, &edit.key, &edit.after)?;
        expected.insert(edit.key.clone(), edit.after.clone());
    }
    (format.parse(&out) == expected).then_some(out)
}

/* What was changed, for each game */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Changed {
    path: PathBuf,
    format: Format,
    /// The file as it was, in Kuro's folder.
    copy: PathBuf,
    edits: Vec<Edit>,
}

type Journal = BTreeMap<String, Vec<Changed>>;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn journal_path(folder: &Path) -> PathBuf {
    folder.join("changes.json")
}

fn journal(folder: &Path) -> Journal {
    std::fs::read(journal_path(folder)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn save(folder: &Path, journal: &Journal) -> Result<(), String> {
    let path = journal_path(folder);
    let json = serde_json::to_vec_pretty(journal).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, json).and_then(|()| std::fs::rename(&temporary, &path)).map_err(|e| e.to_string())
}

pub fn has_changes(folder: &Path, game_id: &str) -> bool {
    journal(folder).contains_key(game_id)
}

/// `advice`: (id, best) of what the player accepted. How many lines changed.
pub fn apply(folder: &Path, game_id: &str, sources: &[Source], advice: &[(&str, &str)]) -> Result<usize, String> {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let mut journal = journal(folder);
    let mut count = 0;
    for source in sources {
        let (encoding, text) = read(&source.path)?;
        let saved = source.format.parse(&text);
        let edits: Vec<Edit> = advice
            .iter()
            .flat_map(|(id, best)| source.table.iter().filter(move |e| e.0 == *id).map(move |e| (e, *best)))
            .flat_map(|(entry, best)| edits(&saved, entry, best))
            .collect();
        if edits.is_empty() {
            continue;
        }
        let text = edited(source.format, &text, &edits).ok_or_else(|| {
            crate::tr!("Les réglages de ce jeu ont une forme inconnue : rien n'a été changé.", "This game's settings have an unknown form: nothing was changed.")
        })?;
        let changed = journal.entry(game_id.to_string()).or_default();
        let index = match changed.iter().position(|c| c.path == source.path) {
            Some(index) => index,
            None => {
                let copy = copy_name(folder, game_id, &source.path);
                std::fs::copy(&source.path, &copy).map_err(|e| e.to_string())?;
                changed.push(Changed { path: source.path.clone(), format: source.format, copy, edits: Vec::new() });
                changed.len() - 1
            }
        };
        count += edits.len();
        merge(&mut changed[index].edits, edits);
        // Written down first: a crash in between leaves nothing unknown.
        save(folder, &journal)?;
        write(&source.path, &encode(encoding, &text))?;
    }
    Ok(count)
}

/// The value to go back to stays the first one, unless the game changed it since.
fn merge(known: &mut Vec<Edit>, new: Vec<Edit>) {
    for edit in new {
        match known.iter_mut().find(|k| k.key == edit.key) {
            Some(k) if k.after == edit.before => k.after = edit.after,
            Some(k) => *k = edit,
            None => known.push(edit),
        }
    }
}

fn copy_name(folder: &Path, game_id: &str, path: &Path) -> PathBuf {
    let id: String = game_id.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    folder.join(format!("{id}-{}", path.file_name().unwrap_or_default().to_string_lossy()))
}

/// Lines the player changed since then keep their new value.
pub fn undo(folder: &Path, game_id: &str) -> Result<usize, String> {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut journal = journal(folder);
    let mut count = 0;
    for changed in journal.get(game_id).cloned().unwrap_or_default() {
        // Deleted since (game removed): nothing left to put back.
        if changed.path.is_file() {
            let (encoding, text) = read(&changed.path)?;
            let saved = changed.format.parse(&text);
            let back: Vec<Edit> = changed
                .edits
                .iter()
                .filter(|e| saved.get(&e.key) == Some(&e.after))
                .map(|e| Edit { key: e.key.clone(), before: e.after.clone(), after: e.before.clone() })
                .collect();
            if !back.is_empty() {
                let text = edited(changed.format, &text, &back)
                    .ok_or_else(|| crate::tr!("Les réglages de ce jeu ont changé de forme.", "This game's settings changed form."))?;
                write(&changed.path, &encode(encoding, &text))?;
                count += back.len();
            }
        }
        let _ = std::fs::remove_file(&changed.copy);
    }
    journal.remove(game_id);
    save(folder, &journal)?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: &[&str] = &["low", "medium", "high", "epic"];

    #[test]
    fn one_value_and_nothing_else() {
        let text = "[A]\r\nbUseVSync=True\r\nFrameRateLimit=60.000000\r\nX::Limit = \"3\"\r\nbUseVSync=True";
        assert_eq!(
            Format::Ini.with(text, "busevsync", "False").unwrap(),
            "[A]\r\nbUseVSync=False\r\nFrameRateLimit=60.000000\r\nX::Limit = \"3\"\r\nbUseVSync=True"
        );
        assert!(Format::Ini.with(text, "limit", "2").unwrap().contains("X::Limit = \"2\"\r\n"));
        assert_eq!(Format::Ini.with(text, "shadows", "0"), None);
        assert_eq!(Format::Quoted.with("\t\"setting.mat_vsync\"\t\t\"1\"\n", "mat_vsync", "0").unwrap(), "\t\"setting.mat_vsync\"\t\t\"0\"\n");
        assert_eq!(Format::Xml.with("  <MSAA value=\"4\" />\n", "msaa", "0").unwrap(), "  <MSAA value=\"0\" />\n");
        // "MSAA" is not "ReflectionMSAA".
        assert_eq!(Format::Xml.with("  <ReflectionMSAA value=\"4\" />\n", "msaa", "0"), None);
        assert_eq!(Format::Colons.with("a:1\nrenderClouds:\"fast\"\n", "renderclouds", "false").unwrap(), "a:1\nrenderClouds:\"false\"\n");
        let roblox = "\t<int name=\"FramerateCap\">60</int>\n";
        assert_eq!(Format::Roblox.with(roblox, "frameratecap", "240").unwrap(), "\t<int name=\"FramerateCap\">240</int>\n");
    }

    #[test]
    fn written_like_the_game_does() {
        let like = |new: New, old: &str| new.like(old);
        assert_eq!(like(New::Number(180), "60.000000").as_deref(), Some("180.000000"));
        assert_eq!(like(New::Number(2), "3").as_deref(), Some("2"));
        assert_eq!(like(New::Flag(false), "True").as_deref(), Some("False"));
        assert_eq!(like(New::Flag(false), "true").as_deref(), Some("false"));
        assert_eq!(like(New::Flag(true), "0").as_deref(), Some("1"));
        assert_eq!(like(New::Flag(false), "256").as_deref(), Some("0"));
        // On, but how much? And words Kuro doesn't know.
        assert_eq!(like(New::Flag(true), "256"), None);
        assert_eq!(like(New::Number(1), "DynamicEpic"), None);
        assert_eq!(like(New::Flag(false), "Enabled"), None);
    }

    #[test]
    fn advice_to_values() {
        assert_eq!(Kind::Level(LEVELS).target("medium"), Some(New::Number(1)));
        assert_eq!(Kind::Level(LEVELS).target("static"), None);
        assert_eq!((Kind::Samples.target("x4"), Kind::Samples.target("off")), (Some(New::Number(4)), Some(New::Number(0))));
        assert_eq!((Kind::Fps(0).target("fps:180"), Kind::Fps(260).target("unlimited")), (Some(New::Number(180)), Some(New::Number(260))));
        let menu = Kind::FpsAmong(&[60, 120, 144, 240]);
        assert_eq!((menu.target("fps:165"), menu.target("fps:360")), (Some(New::Number(240)), Some(New::Number(240))));
        assert_eq!(Kind::Amount.target("chunks:12"), Some(New::Number(12)));
        // Two kinds of reflections: the one already off stays off.
        let saved = Format::Ini.parse("Local=\"3\"\nMoving=\"0\"");
        let found = edits(&saved, &("reflections", &["local", "moving"], Kind::Level(LEVELS)), "medium");
        assert_eq!(found, [Edit { key: "local".into(), before: "3".into(), after: "1".into() }]);
    }

    fn place(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kuro-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    const TABLE: &[Entry] = &[
        ("vsync", &["busevsync"], Kind::Flag),
        ("shadows", &["sg.shadowquality"], Kind::Level(LEVELS)),
        ("frame_limit", &["frameratelimit"], Kind::Fps(0)),
    ];

    #[test]
    fn there_and_back() {
        let folder = place("back");
        let path = folder.join("GameUserSettings.ini");
        // Unreal's UTF-16, with a name that needs it.
        let text = "[A]\r\nPlayer=Zoé\r\nbUseVSync=True\r\nFrameRateLimit=60.000000\r\nsg.ShadowQuality=3\r\n";
        let original = encode(Encoding::Utf16, text);
        std::fs::write(&path, &original).unwrap();
        let data = folder.join("kuro");
        let source = [Source { path: path.clone(), format: Format::Ini, table: TABLE }];
        let now = || decode(&std::fs::read(&path).unwrap()).unwrap();

        assert_eq!(apply(&data, "epic:1", &source, &[("vsync", "off"), ("shadows", "medium")]), Ok(2));
        assert_eq!(now(), (Encoding::Utf16, text.replace("True", "False").replace("Quality=3", "Quality=1")));
        assert!(has_changes(&data, "epic:1") && !has_changes(&data, "epic:2"));

        // A second time, further: the way back still leads to the start.
        assert_eq!(apply(&data, "epic:1", &source, &[("shadows", "low"), ("frame_limit", "unlimited")]), Ok(2));
        assert_eq!(undo(&data, "epic:1"), Ok(3));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(!has_changes(&data, "epic:1"));
        assert_eq!(undo(&data, "epic:1"), Ok(0));
        assert_eq!(std::fs::read_dir(&data).unwrap().count(), 1);

        // What the player set since in the game is theirs.
        apply(&data, "epic:1", &source, &[("vsync", "off"), ("shadows", "low")]).unwrap();
        let (encoding, text) = now();
        std::fs::write(&path, encode(encoding, &text.replace("Quality=0", "Quality=2"))).unwrap();
        assert_eq!(undo(&data, "epic:1"), Ok(1));
        assert!(now().1.contains("sg.ShadowQuality=2") && now().1.contains("bUseVSync=True"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn nothing_written_when_in_doubt() {
        let folder = place("doubt");
        let data = folder.join("kuro");
        let path = folder.join("a.ini");
        let source = [Source { path: path.clone(), format: Format::Ini, table: TABLE }];
        // Not UTF-8: writing it back would lose a letter.
        std::fs::write(&path, b"Player=Zo\xe9\nbUseVSync=True\n").unwrap();
        assert!(apply(&data, "g", &source, &[("vsync", "off")]).is_err());
        // Locked by the player.
        std::fs::write(&path, "bUseVSync=True\n").unwrap();
        let mut rights = std::fs::metadata(&path).unwrap().permissions();
        rights.set_readonly(true);
        std::fs::set_permissions(&path, rights.clone()).unwrap();
        assert!(apply(&data, "g", &source, &[("vsync", "off")]).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "bUseVSync=True\n");
        #[allow(clippy::permissions_set_readonly_false)]
        rights.set_readonly(false);
        std::fs::set_permissions(&path, rights).unwrap();
        // Already so, or not in the file: nothing to do.
        assert_eq!(apply(&data, "g", &source, &[("vsync", "on"), ("shadows", "low")]), Ok(0));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
