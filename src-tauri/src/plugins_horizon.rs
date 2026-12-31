//! Horizon (https://github.com/horizon-rust/horizon): Minecraft Java Edition
//! rewritten in Rust, with its own launcher. Included from `plugins.rs`.
//!
//! The launcher's data folder holds `instances.json` (names, playtime); the
//! game folder holds the instances themselves:
//! - the game folder itself is the default instance, `horizon`
//! - `instances/<slug>/` are the player's own instances
//! - `ports/<slug>/` and `horizon-packs/<id>/` are modpacks, played from their
//!   `home` folder
//!
//! PLAY runs `horizon-launcher play --instance <id>`, the command Horizon puts
//! in its own desktop shortcuts. The game runs with the instance as its
//! working directory.

use super::*;
use serde_json::Value;

pub const PLUGIN_HORIZON: &str = "minecraft_horizon";
pub const SOURCE_HORIZON: &str = "horizon";

/// Id of the instance that plays in the game folder itself.
const DEFAULT_ID: &str = "horizon";

/// The two folders Horizon can be told to keep elsewhere.
#[derive(Debug, Clone, PartialEq)]
struct Roots {
    launcher: PathBuf,
    game: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
struct Instance {
    id: String,
    name: String,
    home: PathBuf,
    version: String,
    last_played: u64,
    played_secs: u64,
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// The per-user (config, data) folders, as Horizon picks them on this system.
fn user_dirs() -> Option<(PathBuf, PathBuf)> {
    #[cfg(target_os = "windows")]
    {
        let roaming = env_dir("APPDATA")?;
        Some((roaming.clone(), roaming))
    }
    #[cfg(target_os = "macos")]
    {
        let support = crate::platform::home_dir()?.join("Library/Application Support");
        Some((support.clone(), support))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Some((crate::platform::xdg_config_home()?, crate::platform::xdg_data_home()?))
    }
}

/// Horizon's folders: an environment variable, else the place chosen in its
/// settings, else the default one.
fn roots_from(
    location: Option<&Value>,
    data: &Path,
    launcher_env: Option<PathBuf>,
    game_env: Option<PathBuf>,
) -> Roots {
    let chosen = |key: &str| {
        location
            .and_then(|v| v.pointer(&format!("/roots/{key}")))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
    };
    Roots {
        launcher: launcher_env
            .or_else(|| chosen("launcher"))
            .unwrap_or_else(|| data.join("horizon-launcher")),
        game: game_env
            .or_else(|| chosen("game"))
            .unwrap_or_else(|| data.join("horizon")),
    }
}

fn roots() -> Option<Roots> {
    let (config, data) = user_dirs()?;
    let pointer = env_dir("HORIZON_LAUNCHER_LOCATION_FILE")
        .unwrap_or_else(|| config.join("horizon-launcher-location").join("location.json"));
    Some(roots_from(
        read_json(&pointer).as_ref(),
        &data,
        env_dir("HORIZON_LAUNCHER_HOME"),
        env_dir("HORIZON_HOME"),
    ))
}

pub fn horizon_dirs() -> Vec<PathBuf> {
    roots()
        .map(|r| r.game)
        .filter(|d| d.is_dir())
        .into_iter()
        .collect()
}

fn subfolders(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut out: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
        .filter(|(name, _)| !name.starts_with('.'))
        .collect();
    out.sort();
    out
}

fn list_instances(roots: &Roots) -> Vec<Instance> {
    let store = read_json(&roots.launcher.join("instances.json")).unwrap_or_default();
    let instance = |id: String, fallback: String, home: PathBuf| {
        let meta = store.get("instances").and_then(|m| m.get(&id));
        let text = |ptr: &str| {
            meta.and_then(|m| m.pointer(ptr))
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string)
        };
        let number = |key: &str| meta.and_then(|m| m.get(key)).and_then(Value::as_u64).unwrap_or(0);
        Instance {
            name: text("/name").unwrap_or(fallback),
            version: text("/java/minecraft").unwrap_or_default(),
            last_played: number("last_played"),
            played_secs: number("played_secs"),
            id,
            home,
        }
    };

    let mut out = Vec::new();
    for (slug, dir) in subfolders(&roots.game.join("instances")) {
        // "horizon" is the default instance's id, so a folder named like it gets a longer one.
        let id = if slug == DEFAULT_ID { format!("instance:{slug}") } else { slug.clone() };
        out.push(instance(id, slug, dir));
    }
    for (folder, prefix) in [("ports", "port"), ("horizon-packs", "pack")] {
        for (slug, dir) in subfolders(&roots.game.join(folder)) {
            let Some(record) = read_json(&dir.join("pack.json")) else {
                continue;
            };
            let field = |key: &str| record.get(key).and_then(Value::as_str).map(str::to_string);
            // Registry packs carry their id in the record; ported ones go by their folder.
            let key = if prefix == "pack" { field("id").unwrap_or_else(|| slug.clone()) } else { slug.clone() };
            out.push(instance(
                format!("{prefix}:{key}"),
                field("name").unwrap_or(slug),
                dir.join("home"),
            ));
        }
    }
    let hidden = store.get("default_hidden").and_then(Value::as_bool).unwrap_or(false);
    if roots.game.is_dir() && (!hidden || out.is_empty()) {
        out.insert(0, instance(DEFAULT_ID.to_string(), "Horizon".to_string(), roots.game.clone()));
    }
    out
}

fn games_in(roots: &Roots) -> Vec<Game> {
    list_instances(roots)
        .into_iter()
        .map(|i| {
            instance_to_game(InstanceInfo {
                source: SOURCE_HORIZON,
                key: i.id,
                name: i.name,
                icon_path: Some(i.home.join("icon.png")),
                instance_dir: i.home.clone(),
                game_dir: i.home,
                tag: instance_tag("Horizon", &i.version, None),
                last_played: i.last_played,
                playtime_minutes: i.played_secs / 60,
            })
        })
        .collect()
}

pub fn scan_horizon() -> Vec<Game> {
    roots().map(|r| games_in(&r)).unwrap_or_default()
}

fn horizon_exe() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let candidates: Vec<PathBuf> = env_dir("LOCALAPPDATA")
        .map(|d| d.join("Programs").join("Horizon Launcher").join("horizon-launcher.exe"))
        .into_iter()
        .collect();
    #[cfg(target_os = "macos")]
    let candidates: Vec<PathBuf> = [Some(PathBuf::from("/Applications")), crate::platform::home_dir().map(|h| h.join("Applications"))]
        .into_iter()
        .flatten()
        .flat_map(|dir| subfolders(&dir))
        .filter(|(name, _)| name.ends_with(".app"))
        .map(|(_, app)| app.join("Contents/MacOS/horizon-launcher"))
        .collect();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let candidates: Vec<PathBuf> = crate::platform::which("horizon-launcher")
        .into_iter()
        .chain(crate::platform::home_dir().map(|h| h.join(".local/bin/horizon-launcher")))
        .collect();
    candidates.into_iter().find(|p| p.is_file())
}

pub fn launch_horizon(game: &Game) -> Result<(), String> {
    let home = game.install_dir.as_deref().map(Path::new);
    let id = roots()
        .map(|r| list_instances(&r))
        .unwrap_or_default()
        .into_iter()
        .find(|i| Some(i.home.as_path()) == home)
        .map(|i| i.id)
        .ok_or_else(|| {
            crate::i18n::pick([
                "Cette instance Horizon n'existe plus",
                "This Horizon instance no longer exists",
                "Esta instancia de Horizon ya no existe",
                "Diese Horizon-Instanz existiert nicht mehr",
                "Ta instancja Horizon już nie istnieje",
            ])
            .to_string()
        })?;
    let exe = horizon_exe().ok_or_else(|| {
        crate::i18n::pick([
            "Launcher Horizon introuvable : installez-le sur ce PC, puis réessayez",
            "Horizon launcher not found: install it on this PC, then try again",
            "No se encuentra el launcher de Horizon: instálalo en este PC y vuelve a intentarlo",
            "Horizon-Launcher nicht gefunden: Installiere ihn auf diesem PC und versuche es erneut",
            "Nie znaleziono launchera Horizon: zainstaluj go na tym komputerze i spróbuj ponownie",
        ])
        .to_string()
    })?;
    crate::platform::host_env(&mut Command::new(exe))
        .args(["play", "--instance", &id])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Horizon: {e}"))
}

/// The game itself (`horizon-client`), or the real Minecraft for Java instances.
fn is_horizon_game(e: &ProcEntry) -> bool {
    e.name.starts_with("horizon-client") || is_java_process(e)
}

pub fn horizon_pids(game: &Game, snapshot: &ProcSnapshot) -> Vec<u32> {
    let Some(dir) = game.install_dir.as_deref() else {
        return Vec::new();
    };
    if ["instances", "ports", "horizon-packs"].iter().any(|d| Path::new(dir).join(d).is_dir()) {
        // The default instance: the other ones live inside its folder, so only
        // the folder itself counts.
        let target = norm_path(dir);
        return snapshot
            .entries
            .iter()
            .filter(|e| is_horizon_game(e) && e.haystacks.iter().any(|h| *h == target))
            .map(|e| e.pid)
            .collect();
    }
    snapshot.pids_referencing_dir(Path::new(dir), is_horizon_game)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(tag: &str) -> Roots {
        let root = std::env::temp_dir().join(format!("kuro-horizon-{tag}-{}", std::process::id()));
        let roots = Roots { launcher: root.join("launcher"), game: root.join("game") };
        for dir in ["instances/pvp", "instances/horizon", "ports/atm9/home", "horizon-packs/x1/home", "ports/broken"] {
            fs::create_dir_all(roots.game.join(dir)).unwrap();
        }
        fs::create_dir_all(&roots.launcher).unwrap();
        fs::write(roots.game.join("ports/atm9/pack.json"), r#"{"name":"All the Mods 9"}"#).unwrap();
        fs::write(roots.game.join("horizon-packs/x1/pack.json"), r#"{"id":"sky-pack","name":"Sky Pack"}"#).unwrap();
        fs::write(
            roots.launcher.join("instances.json"),
            r#"{"instances":{"pvp":{"name":"PvP 1.8","played_secs":7200,"last_played":1700000000,"java":{"minecraft":"1.8.9"}}},"default_hidden":false}"#,
        )
        .unwrap();
        roots
    }

    fn cleanup(roots: &Roots) {
        let _ = fs::remove_dir_all(roots.game.parent().unwrap());
    }

    #[test]
    fn lists_every_kind_of_instance() {
        let roots = fixture("list");
        let found: Vec<(String, String)> = list_instances(&roots).into_iter().map(|i| (i.id, i.name)).collect();
        let games = games_in(&roots);
        cleanup(&roots);
        let expected = [
            ("horizon", "Horizon"),
            ("instance:horizon", "horizon"),
            ("pvp", "PvP 1.8"),
            ("port:atm9", "All the Mods 9"),
            ("pack:sky-pack", "Sky Pack"),
        ];
        assert_eq!(found, expected.map(|(a, b)| (a.to_string(), b.to_string())));

        let pvp = games.iter().find(|g| g.name == "PvP 1.8").unwrap();
        assert_eq!(pvp.id, "mc_horizon_pvp");
        assert_eq!(pvp.tag, "Horizon · 1.8.9");
        assert_eq!(pvp.playtime_minutes, 120);
        assert_eq!(pvp.last_played, 1_700_000_000);
        let ids: HashSet<_> = games.iter().map(|g| &g.id).collect();
        assert_eq!(ids.len(), games.len());
    }

    #[test]
    fn hidden_default_stays_out_while_others_exist() {
        let roots = fixture("hidden");
        fs::write(roots.launcher.join("instances.json"), r#"{"default_hidden":true}"#).unwrap();
        let with_others = list_instances(&roots).iter().any(|i| i.id == DEFAULT_ID);
        for dir in ["instances", "ports", "horizon-packs"] {
            fs::remove_dir_all(roots.game.join(dir)).unwrap();
        }
        let alone = list_instances(&roots).iter().any(|i| i.id == DEFAULT_ID);
        cleanup(&roots);
        assert!(!with_others);
        assert!(alone);
    }

    #[test]
    fn folders_follow_env_then_settings_then_default() {
        let data = Path::new("/data");
        let moved = serde_json::json!({"version": 1, "roots": {"game": "/games/hz"}});
        assert_eq!(
            roots_from(None, data, None, None),
            Roots { launcher: data.join("horizon-launcher"), game: data.join("horizon") }
        );
        assert_eq!(roots_from(Some(&moved), data, None, None).game, PathBuf::from("/games/hz"));
        assert_eq!(
            roots_from(Some(&moved), data, None, Some(PathBuf::from("/env"))).game,
            PathBuf::from("/env")
        );
    }

    #[test]
    fn default_instance_ignores_games_of_the_others() {
        let roots = fixture("pids");
        let entry = |pid, name: &str, dir: PathBuf| ProcEntry {
            pid,
            name: name.to_string(),
            haystacks: vec!["/opt/horizon/bin".to_string(), norm_path(&dir.to_string_lossy())],
        };
        let snapshot = ProcSnapshot {
            entries: vec![
                entry(1, "horizon-client", roots.game.clone()),
                entry(2, "horizon-client", roots.game.join("instances/pvp")),
                entry(3, "horizon-launcher", roots.game.join("instances/pvp")),
            ],
        };
        let games = games_in(&roots);
        let pids = |id: &str| horizon_pids(games.iter().find(|g| g.id == id).unwrap(), &snapshot);
        let (default, pvp) = (pids("mc_horizon_horizon"), pids("mc_horizon_pvp"));
        cleanup(&roots);
        assert_eq!(default, vec![1]);
        assert_eq!(pvp, vec![2]);
    }
}
