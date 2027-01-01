//! Graphics settings worth changing in each game: Kuro reads the settings file
//! the game saves and compares it with what suits this PC. It only writes in it
//! when the player asks (`game_settings.rs`), and never touches the game itself. Games whose file can't be read get the advice alone.
//! Games made with Unreal Engine all save the same way: any of them works.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::game_settings::{self, Entry, Format, Kind, Source};
use crate::models::Game;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    /// As many frames and as little delay as possible.
    Fast,
    /// Good looks, without the settings that cost far more than they show.
    Nice,
}

/// The page words it from these codes ("fps:180", "medium", "on_boost"…).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Tip {
    id: &'static str,
    /// As the game saved it. None when Kuro can't tell.
    now: Option<String>,
    best: String,
    /// Worth changing.
    change: bool,
    /// Among those that count the most.
    big: bool,
    /// Kuro can write it in the game's file.
    write: bool,
}

#[derive(Serialize, Debug)]
pub struct GameTips {
    game_id: String,
    name: String,
    /// Where to find them in the game's menus (worded by the page).
    menu: &'static str,
    goal: Goal,
    /// The game's own file was read.
    read: bool,
    /// Kuro changed some of them: it can put them back.
    applied: bool,
    tips: Vec<Tip>,
}

/// What the advice depends on.
#[derive(Clone, Debug)]
struct Pc {
    hz: u32,
    vram_gb: u32,
    nvidia: bool,
    laptop: bool,
    threads: usize,
}

impl Pc {
    fn read() -> Self {
        let gpu = crate::health::main_gpu();
        Self {
            hz: crate::health::best_hz().unwrap_or(60),
            vram_gb: gpu.as_ref().map_or(4, |g| g.vram_gb),
            nvidia: gpu.is_some_and(|g| g.name.to_uppercase().contains("NVIDIA")),
            laptop: crate::health::has_battery(),
            threads: std::thread::available_parallelism().map_or(4, |n| n.get()),
        }
    }
}

/* Reading settings files */

/// Setting names in lowercase, without what comes before "::" or ".".
pub type Saved = HashMap<String, String>;

/// Unreal writes some of its files in UTF-16.
fn read_text(path: &Path) -> Option<String> {
    const LIMIT: u64 = 4 * 1024 * 1024;
    if std::fs::metadata(path).ok()?.len() > LIMIT {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    Some(match bytes.as_slice() {
        [0xff, 0xfe, rest @ ..] => {
            String::from_utf16_lossy(&rest.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())
        }
        other => String::from_utf8_lossy(other).trim_start_matches('\u{feff}').to_string(),
    })
}

fn last_modified(path: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(path).ok()?.modified().ok()
}

fn newest(paths: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    paths.into_iter().filter_map(|p| Some((last_modified(&p)?, p))).max().map(|(_, p)| p)
}

fn subfolders(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()
}

/// `Name=value` and `Name = "value"`. The first one of a name counts.
pub fn ini(text: &str) -> Saved {
    let mut out = Saved::new();
    for line in text.lines() {
        let Some((name, value)) = line.split_once('=') else { continue };
        let name = name.trim().rsplit("::").next().unwrap_or_default().to_lowercase();
        out.entry(name).or_insert_with(|| value.trim().trim_matches('"').to_string());
    }
    out
}

/// `"setting.name"  "value"` (Source games).
pub fn quoted(text: &str) -> Saved {
    let mut out = Saved::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('"').collect();
        if let [_, name, _, value, ..] = parts[..] {
            let name = name.strip_prefix("setting.").unwrap_or(name).to_lowercase();
            out.entry(name).or_insert_with(|| value.to_string());
        }
    }
    out
}

/// `<Name value="x" />` and `<name>x</name>` (Rockstar games).
pub fn xml(text: &str) -> Saved {
    let mut out = Saved::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(tag) = line.strip_prefix('<') else { continue };
        let end = tag.find([' ', '>', '/']).unwrap_or(tag.len());
        let (name, rest) = tag.split_at(end);
        let value = match rest.split_once("value=\"") {
            Some((_, v)) => v.split('"').next(),
            None => rest.strip_prefix('>').and_then(|v| v.split('<').next()).filter(|v| !v.is_empty()),
        };
        if let Some(v) = value {
            out.entry(name.to_lowercase()).or_insert_with(|| v.to_string());
        }
    }
    out
}

/// `name:value` (Minecraft).
pub fn colons(text: &str) -> Saved {
    text.lines().filter_map(|l| l.split_once(':')).map(|(n, v)| (n.trim().to_lowercase(), v.trim().trim_matches('"').to_string())).collect()
}

fn num(saved: &Saved, name: &str) -> Option<f32> {
    saved.get(name)?.parse().ok()
}

fn level(saved: &Saved, name: &str) -> Option<usize> {
    num(saved, name).filter(|v| *v >= 0.0).map(|v| v as usize)
}

fn flag(saved: &Saved, name: &str) -> Option<bool> {
    match saved.get(name)?.to_lowercase().as_str() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

/* Building the advice */

const LOW_TO_ULTRA: &[&str] = &["low", "medium", "high", "ultra"];
const LOW_TO_VERY_HIGH: &[&str] = &["low", "medium", "high", "very_high"];
const OFF_TO_ULTRA: &[&str] = &["off", "low", "medium", "high", "ultra"];
const UNREAL: &[&str] = &["low", "medium", "high", "epic", "cinematic"];
const GTA5_LEVELS: &[&str] = &["normal", "high", "very_high", "ultra"];
const REFLEX: &[&str] = &["off", "on", "on_boost"];

struct Advice<'a> {
    pc: &'a Pc,
    goal: Goal,
    tips: Vec<Tip>,
}

impl Advice<'_> {
    fn add(&mut self, id: &'static str, now: Option<String>, best: impl Into<String>, change: bool, big: bool) {
        self.tips.push(Tip { id, now, best: best.into(), change, big, write: false });
    }

    fn for_goal<T>(&self, fast: T, nice: T) -> T {
        if self.goal == Goal::Fast { fast } else { nice }
    }

    /// At most `fast` or `nice`, as places in `names`. Lower is never a fault.
    fn at_most(&mut self, id: &'static str, big: bool, now: Option<usize>, names: &[&str], fast: usize, nice: usize) {
        let best = self.for_goal(fast, nice).min(names.len() - 1);
        let now = now.map(|n| n.min(names.len() - 1));
        self.add(id, now.map(|n| names[n].into()), names[best], now.is_some_and(|n| n > best), big);
    }

    fn switch(&mut self, id: &'static str, big: bool, now: Option<bool>, best: bool) {
        let word = |on: bool| if on { "on" } else { "off" };
        self.add(id, now.map(|n| word(n).into()), word(best), now.is_some_and(|n| n != best), big);
    }

    /// Adds delay. With good looks in mind it stays a matter of taste.
    fn vsync(&mut self, now: Option<bool>) {
        if self.goal == Goal::Fast {
            self.switch("vsync", true, now, false);
        }
    }

    /// `now`: 0 when there is no limit. A limit below the screen wastes it.
    fn frame_limit(&mut self, now: Option<u32>) {
        let hz = self.pc.hz;
        let word = |v: u32| if v == 0 { "unlimited".to_string() } else { format!("fps:{v}") };
        let low = now.is_some_and(|v| v != 0 && v + 5 < hz);
        let best = if low || self.pc.laptop || self.goal == Goal::Nice { word(hz) } else { word(0) };
        self.add("frame_limit", now.map(word), best, low, true);
    }

    /// 0 off, 1 on, 2 on with boost.
    fn reflex(&mut self, now: Option<usize>) {
        if !self.pc.nvidia {
            return;
        }
        // Boost keeps the card at full speed: too hot for most laptops.
        let best = if self.pc.laptop || self.goal == Goal::Nice { 1 } else { 2 };
        self.add("reflex", now.map(|n| REFLEX[n.min(2)].into()), REFLEX[best], now == Some(0), true);
    }

    fn fullscreen(&mut self, now: Option<&str>) {
        if self.goal == Goal::Fast {
            self.add("fullscreen", now.map(Into::into), "fullscreen", now.is_some_and(|n| n != "fullscreen"), false);
        }
    }

    /// They cost memory, hardly any frames: as high as the card can hold.
    fn textures(&mut self, now: Option<usize>, names: &[&str]) {
        let top = names.len() - 1;
        let best = match self.pc.vram_gb {
            12.. => 3,
            6..=11 => 2,
            4..=5 => 1,
            _ => 0,
        }
        .min(top);
        let now = now.map(|n| n.min(top));
        // 8 GB hold the step above in many games: not a fault.
        let too_much = now.is_some_and(|n| n > best + usize::from(self.pc.vram_gb >= 8));
        let change = too_much || now.is_some_and(|n| n < best && self.goal == Goal::Nice);
        self.add("textures", now.map(|n| names[n].into()), names[best], change, too_much);
    }
}

/* Each game */

fn cs2(a: &mut Advice, v: &Saved, machine: &Saved) {
    a.frame_limit(num(machine, "fps_max").map(|f| f as u32));
    a.vsync(flag(v, "mat_vsync"));
    a.reflex(level(v, "r_low_latency"));
    let screen = match (flag(v, "fullscreen"), flag(v, "nowindowborder")) {
        (Some(true), _) => Some("fullscreen"),
        (Some(false), Some(true)) => Some("borderless"),
        (Some(false), _) => Some("windowed"),
        _ => None,
    };
    a.fullscreen(screen);
    a.at_most("shadows", true, level(v, "videocfg_shadow_quality"), LOW_TO_VERY_HIGH, 1, 2);
    a.at_most("ao", true, level(v, "videocfg_ao_detail"), &["off", "medium", "high"], 0, 1);
    let msaa = level(v, "msaa_samples").map(|n| n.checked_ilog2().unwrap_or(0) as usize);
    let most = if a.pc.vram_gb >= 8 { 2 } else { 1 };
    a.at_most("msaa", false, msaa, &["off", "x2", "x4", "x8"], most, most);
    a.at_most("shaders", false, level(v, "shaderquality"), &["low", "high"], 0, 1);
    a.at_most("particles", false, level(v, "videocfg_particle_detail"), LOW_TO_VERY_HIGH, 0, 2);
    a.add("dynamic_shadows", None, "all", false, false);
}

fn overwatch(a: &mut Advice, v: &Saved) {
    a.vsync(flag(v, "verticalsyncenabled"));
    a.reflex(level(v, "reflexmode"));
    if flag(v, "usecustomframerates") == Some(true) {
        a.frame_limit(num(v, "frameratecap").map(|f| f as u32));
    }
    let reflections = match (level(v, "localreflections"), level(v, "sslrdetaillevel")) {
        (None, None) => None,
        (local, moving) => Some(local.unwrap_or(0).max(moving.unwrap_or(0))),
    };
    a.at_most("reflections", true, reflections, OFF_TO_ULTRA, 0, 1);
    a.at_most("shadows", true, level(v, "directionalshadowdetail"), OFF_TO_ULTRA, 1, 2);
    a.at_most("ao", true, level(v, "ssaodetail"), OFF_TO_ULTRA, 0, 1);
    a.at_most("fog", false, level(v, "localfogdetail"), OFF_TO_ULTRA, 1, 2);
    a.at_most("effects", false, level(v, "effectsquality"), OFF_TO_ULTRA, 1, 2);
    a.at_most("model", false, level(v, "modelquality"), OFF_TO_ULTRA, 1, 3);
    if flag(v, "usecustomworldscale") == Some(true) {
        let scale = num(v, "maxworldscale").map(|s| s as u32);
        a.add("render_scale", scale.map(|s| format!("%:{s}")), "%:100", scale.is_some_and(|s| s > 100), true);
    }
}

fn valorant(a: &mut Advice, unreal: &Saved, riot: &Saved) {
    // The game only saves what was changed: no line means no limit.
    let limited = flag(riot, "limitframeratealways") == Some(true);
    let limit = if limited { num(riot, "maxframeratealways").map(|f| f as u32) } else { Some(0) };
    a.frame_limit(limit.filter(|_| !riot.is_empty()));
    a.vsync(flag(unreal, "busevsync"));
    a.reflex(level(riot, "nvidiareflexlowlatencysetting"));
    if a.pc.threads >= 8 {
        a.switch("multithread", true, flag(riot, "multithreadedrenderingenabled"), true);
    }
    a.fullscreen(unreal_screen(unreal));
    let names = &["low", "medium", "high"];
    a.at_most("material", false, level(riot, "materialquality"), names, 0, 2);
    a.at_most("detail", false, level(riot, "detailquality"), names, 0, 2);
    a.at_most("interface", false, level(riot, "uiquality"), names, 0, 2);
    a.at_most("bloom", false, level(riot, "bloomquality"), &["off", "on"], 0, 1);
    if a.goal == Goal::Fast {
        a.switch("distortion", false, flag(riot, "disabledistortion").map(|off| !off), false);
    }
}

fn unreal_screen(v: &Saved) -> Option<&'static str> {
    match level(v, "fullscreenmode")? {
        0 => Some("fullscreen"),
        1 => Some("borderless"),
        _ => Some("windowed"),
    }
}

fn fortnite(a: &mut Advice, v: &Saved) {
    a.frame_limit(num(v, "frameratelimit").map(|f| f as u32));
    a.vsync(flag(v, "busevsync"));
    a.reflex(level(v, "latencytweak2"));
    a.fullscreen(unreal_screen(v));
    let performance = v.get("preferredfeaturelevel").map(|f| f.eq_ignore_ascii_case("es31"));
    if a.goal == Goal::Fast {
        let now = performance.map(|p| if p { "performance" } else { "directx" }.to_string());
        a.add("render_mode", now, "performance", performance == Some(false), true);
    }
    a.at_most("shadows", true, level(v, "sg.shadowquality"), UNREAL, 0, 2);
    if performance != Some(true) {
        a.at_most("gi", true, level(v, "sg.globalilluminationquality"), UNREAL, 0, 2);
        a.at_most("reflections", true, level(v, "sg.reflectionquality"), UNREAL, 0, 2);
        a.switch("nanite", true, flag(v, "busenanite"), a.goal == Goal::Nice && a.pc.vram_gb >= 8);
    }
    a.at_most("view_distance", false, level(v, "sg.viewdistancequality"), UNREAL, 1, 3);
    a.at_most("effects", false, level(v, "sg.effectsquality"), UNREAL, 0, 2);
    a.at_most("post", false, level(v, "sg.postprocessquality"), UNREAL, 0, 2);
    a.switch("motion_blur", false, flag(v, "bmotionblur"), false);
}

fn apex(a: &mut Advice, v: &Saved) {
    a.vsync(level(v, "mat_vsync_mode").map(|m| m > 0));
    a.reflex(None);
    a.switch("volumetric", true, flag(v, "volumetric_lighting"), a.goal == Goal::Nice);
    a.at_most("ao", true, level(v, "ssao_quality"), OFF_TO_ULTRA, 0, 1);
    a.switch("sun_shadows", true, flag(v, "csm_enabled"), a.goal == Goal::Nice);
    a.switch("decals", false, level(v, "r_decals").map(|n| n > 0), a.goal == Goal::Nice);
    a.switch("ragdolls", false, level(v, "cl_ragdoll_maxcount").map(|n| n > 0), a.goal == Goal::Nice);
    if let (Some(full), border) = (flag(v, "fullscreen"), flag(v, "nowindowborder")) {
        a.fullscreen(Some(if full { "fullscreen" } else if border == Some(true) { "borderless" } else { "windowed" }));
    }
}

fn league(a: &mut Advice, v: &Saved) {
    a.vsync(flag(v, "waitforverticalsync"));
    let names = &["off", "low", "medium", "high", "very_high"];
    a.at_most("shadows", true, level(v, "shadowquality"), names, 0, 3);
    let names = &["very_low", "low", "medium", "high", "very_high"];
    a.at_most("effects", false, level(v, "effectsquality"), names, 2, 4);
    a.at_most("environment", false, level(v, "environmentquality"), names, 2, 4);
    let screen = level(v, "windowmode").map(|m| ["fullscreen", "windowed", "borderless"][m.min(2)]);
    a.fullscreen(screen);
}

fn gta5(a: &mut Advice, v: &Saved) {
    a.vsync(level(v, "vsync").map(|n| n > 0));
    let samples = |name: &str| level(v, name).map(|n| n.checked_ilog2().unwrap_or(0) as usize);
    const MSAA: &[&str] = &["off", "x2", "x4", "x8"];
    a.at_most("msaa", true, samples("msaa"), MSAA, 0, 0);
    a.at_most("reflection_msaa", true, samples("reflectionmsaa"), MSAA, 0, 0);
    a.at_most("grass", true, level(v, "grassquality"), GTA5_LEVELS, 0, 1);
    a.switch("far_detail", true, num(v, "maxlodscale").map(|n| n > 0.0), false);
    a.at_most("shadows", false, level(v, "shadowquality"), GTA5_LEVELS, 0, 2);
    if a.goal == Goal::Fast {
        a.switch("long_shadows", false, flag(v, "shadow_longshadows"), false);
    }
    a.at_most("post", false, level(v, "postfx"), GTA5_LEVELS, 0, 2);
    a.at_most("reflections", false, level(v, "reflectionquality"), GTA5_LEVELS, 0, 2);
}

fn rdr2(a: &mut Advice, v: &Saved) {
    let named = |name: &str| {
        let word = v.get(name)?.strip_prefix("kSettingLevel_")?.to_lowercase();
        LOW_TO_ULTRA.iter().position(|n| *n == word)
    };
    a.vsync(level(v, "vsync").map(|n| n > 0));
    a.reflex(v.get("reflexsettings").map(|r| usize::from(!r.ends_with("_Off"))));
    a.at_most("volumetric", true, named("volumetricsquality"), LOW_TO_ULTRA, 0, 1);
    a.at_most("msaa", true, level(v, "msaa").map(|n| n.min(3)), &["off", "x2", "x4", "x8"], 0, 0);
    a.at_most("shadows", true, named("shadowquality"), LOW_TO_ULTRA, 1, 2);
    a.at_most("water", true, named("waterreflectionquality"), LOW_TO_ULTRA, 0, 1);
    a.at_most("grass_shadows", false, named("shadowgrassshadows"), LOW_TO_ULTRA, 0, 1);
    a.switch("tree_tessellation", false, flag(v, "treetessellationenabled"), false);
    a.textures(named("texturequality"), LOW_TO_ULTRA);
}

fn minecraft(a: &mut Advice, v: &Saved) {
    a.vsync(flag(v, "enablevsync"));
    // 260 is "Unlimited" in the game's menu.
    a.frame_limit(num(v, "maxfps").map(|f| if f >= 260.0 { 0 } else { f as u32 }));
    for (id, name, fast, nice) in [("render_distance", "renderdistance", 10, 16), ("simulation_distance", "simulationdistance", 6, 10)] {
        let (now, most) = (level(v, name), a.for_goal(fast, nice));
        a.add(id, now.map(|n| format!("chunks:{n}")), format!("chunks:{most}"), now.is_some_and(|n| n > most), true);
    }
    if a.goal == Goal::Fast {
        a.switch("entity_shadows", false, flag(v, "entityshadows"), false);
        a.switch("clouds", false, v.get("renderclouds").map(|c| c != "false"), false);
    }
    a.add("sodium", None, "try", false, true);
}

fn roblox(a: &mut Advice, v: &Saved) {
    // Below zero: the game's own default, 60.
    a.frame_limit(num(v, "frameratecap").map(|f| if f <= 0.0 { 60 } else { f as u32 }));
}

/// THE FINALS and ARC Raiders save a few settings of their own.
fn embark(a: &mut Advice, v: &Saved) {
    a.reflex(v.get("nvreflexmode").map(|m| match m.to_lowercase().as_str() {
        "off" | "disabled" => 0,
        m if m.contains("boost") => 2,
        _ => 1,
    }));
    const NAMES: &[&str] = &["static", "low", "medium", "high", "epic"];
    let light = v.get("rtxgiquality").and_then(|q| {
        let q = q.to_lowercase();
        NAMES.iter().position(|n| q.ends_with(n))
    });
    a.at_most("gi", true, light, NAMES, 0, 3);
    if a.goal == Goal::Fast {
        a.switch("frame_generation", false, v.get("dlssframegenerationmode").map(|m| !m.eq_ignore_ascii_case("off")), false);
    }
}

/// Any game made with Unreal Engine. Epic's own target for 60 FPS is "High"
/// for light and reflections, "Epic" being made for 30.
fn unreal(a: &mut Advice, v: &Saved) {
    let has = |a: &Advice, id: &str| a.tips.iter().any(|t| t.id == id);
    a.vsync(flag(v, "busevsync"));
    a.frame_limit(num(v, "frameratelimit").map(|f| f as u32));
    for (id, name, big, fast, nice) in [
        ("gi", "sg.globalilluminationquality", true, 1, 2),
        ("shadows", "sg.shadowquality", true, 1, 2),
        ("reflections", "sg.reflectionquality", true, 1, 2),
        ("effects", "sg.effectsquality", false, 1, 2),
        ("post", "sg.postprocessquality", false, 1, 2),
        ("foliage", "sg.foliagequality", false, 1, 2),
        ("view_distance", "sg.viewdistancequality", false, 2, 3),
    ] {
        let now = level(v, name);
        if now.is_some() && !has(a, id) {
            a.at_most(id, big, now, UNREAL, fast, nice);
        }
    }
    if let now @ Some(_) = level(v, "sg.texturequality") {
        a.textures(now, UNREAL);
    }
}

/* Advice alone */

fn rocket_league(a: &mut Advice) {
    a.vsync(None);
    a.frame_limit(None);
    a.at_most("antialiasing", false, None, &["off", "low"], 0, 1);
    a.switch("ao", true, None, a.goal == Goal::Nice);
    a.switch("bloom", false, None, a.goal == Goal::Nice);
    a.switch("motion_blur", false, None, false);
}

fn rainbow_six(a: &mut Advice) {
    a.vsync(None);
    a.reflex(None);
    a.frame_limit(None);
    a.at_most("shadows", true, None, LOW_TO_ULTRA, 1, 2);
    a.at_most("shaders", true, None, LOW_TO_ULTRA, 0, 2);
    a.switch("ao", true, None, a.goal == Goal::Nice);
    a.at_most("reflections", false, None, LOW_TO_ULTRA, 0, 1);
    a.textures(None, LOW_TO_ULTRA);
}

fn cyberpunk(a: &mut Advice) {
    a.at_most("reflections", true, None, LOW_TO_ULTRA, 0, 1);
    a.at_most("volumetric", true, None, LOW_TO_ULTRA, 0, 1);
    a.at_most("clouds", true, None, LOW_TO_ULTRA, 1, 1);
    a.at_most("ao", false, None, LOW_TO_ULTRA, 0, 1);
    a.switch("ray_tracing", true, None, a.goal == Goal::Nice && a.pc.nvidia && a.pc.vram_gb >= 12);
    a.textures(None, LOW_TO_ULTRA);
}

fn marvel_rivals(a: &mut Advice) {
    let mut guide = Advice { pc: a.pc, goal: a.goal, tips: Vec::new() };
    guide.vsync(None);
    guide.reflex(None);
    guide.frame_limit(None);
    guide.add("gi", None, "ssgi_low", false, true);
    guide.at_most("shadows", true, None, LOW_TO_ULTRA, 0, 1);
    guide.at_most("reflections", false, None, LOW_TO_ULTRA, 0, 1);
    guide.at_most("effects", false, None, LOW_TO_ULTRA, 0, 1);
    guide.switch("frame_generation", false, None, false);
    for tip in guide.tips {
        if !a.tips.iter().any(|t| t.id == tip.id) {
            a.tips.push(tip);
        }
    }
}

/* Where each game writes what Kuro can set. Left out: the display mode (the
   resolution goes with it), games that keep their settings online or whose
   anti-cheat guards the file (VALORANT, League of Legends), RDR2, whose file
   can be locked on a preset. */

const CS2_VIDEO: &[Entry] = &[
    ("vsync", &["mat_vsync"], Kind::Flag),
    ("reflex", &["r_low_latency"], Kind::Level(REFLEX)),
    ("shadows", &["videocfg_shadow_quality"], Kind::Level(LOW_TO_VERY_HIGH)),
    ("ao", &["videocfg_ao_detail"], Kind::Level(&["off", "medium", "high"])),
    ("msaa", &["msaa_samples"], Kind::Samples),
    ("shaders", &["shaderquality"], Kind::Level(&["low", "high"])),
    ("particles", &["videocfg_particle_detail"], Kind::Level(LOW_TO_VERY_HIGH)),
];
const CS2_MACHINE: &[Entry] = &[("frame_limit", &["fps_max"], Kind::Fps(0))];
const OVERWATCH: &[Entry] = &[
    ("vsync", &["verticalsyncenabled"], Kind::Flag),
    ("reflex", &["reflexmode"], Kind::Level(REFLEX)),
    // 600 is the most the game takes.
    ("frame_limit", &["frameratecap"], Kind::Fps(600)),
    ("reflections", &["localreflections", "sslrdetaillevel"], Kind::Level(OFF_TO_ULTRA)),
    ("shadows", &["directionalshadowdetail"], Kind::Level(OFF_TO_ULTRA)),
    ("ao", &["ssaodetail"], Kind::Level(OFF_TO_ULTRA)),
    ("fog", &["localfogdetail"], Kind::Level(OFF_TO_ULTRA)),
    ("effects", &["effectsquality"], Kind::Level(OFF_TO_ULTRA)),
    ("model", &["modelquality"], Kind::Level(OFF_TO_ULTRA)),
    ("render_scale", &["maxworldscale"], Kind::Amount),
];
const FORTNITE: &[Entry] = &[
    ("vsync", &["busevsync"], Kind::Flag),
    ("frame_limit", &["frameratelimit"], Kind::Fps(0)),
    ("reflex", &["latencytweak2"], Kind::Level(REFLEX)),
    ("nanite", &["busenanite"], Kind::Flag),
    ("motion_blur", &["bmotionblur"], Kind::Flag),
    ("shadows", &["sg.shadowquality"], Kind::Level(UNREAL)),
    ("gi", &["sg.globalilluminationquality"], Kind::Level(UNREAL)),
    ("reflections", &["sg.reflectionquality"], Kind::Level(UNREAL)),
    ("view_distance", &["sg.viewdistancequality"], Kind::Level(UNREAL)),
    ("effects", &["sg.effectsquality"], Kind::Level(UNREAL)),
    ("post", &["sg.postprocessquality"], Kind::Level(UNREAL)),
];
const APEX: &[Entry] = &[
    ("vsync", &["mat_vsync_mode"], Kind::Flag),
    ("volumetric", &["volumetric_lighting"], Kind::Flag),
    ("ao", &["ssao_quality"], Kind::Level(OFF_TO_ULTRA)),
    ("sun_shadows", &["csm_enabled"], Kind::Flag),
    ("decals", &["r_decals"], Kind::Flag),
    ("ragdolls", &["cl_ragdoll_maxcount"], Kind::Flag),
];
const GTA5: &[Entry] = &[
    ("vsync", &["vsync"], Kind::Flag),
    ("msaa", &["msaa"], Kind::Samples),
    ("reflection_msaa", &["reflectionmsaa"], Kind::Samples),
    ("grass", &["grassquality"], Kind::Level(GTA5_LEVELS)),
    ("far_detail", &["maxlodscale"], Kind::Flag),
    ("shadows", &["shadowquality"], Kind::Level(GTA5_LEVELS)),
    ("long_shadows", &["shadow_longshadows"], Kind::Flag),
    ("post", &["postfx"], Kind::Level(GTA5_LEVELS)),
    ("reflections", &["reflectionquality"], Kind::Level(GTA5_LEVELS)),
];
const MINECRAFT: &[Entry] = &[
    ("vsync", &["enablevsync"], Kind::Flag),
    ("frame_limit", &["maxfps"], Kind::Fps(260)),
    ("render_distance", &["renderdistance"], Kind::Amount),
    ("simulation_distance", &["simulationdistance"], Kind::Amount),
    ("entity_shadows", &["entityshadows"], Kind::Flag),
    ("clouds", &["renderclouds"], Kind::Flag),
];
const ROBLOX: &[Entry] = &[("frame_limit", &["frameratecap"], Kind::FpsAmong(&[60, 120, 144, 240]))];
const ANY_UNREAL: &[Entry] = &[
    ("vsync", &["busevsync"], Kind::Flag),
    ("frame_limit", &["frameratelimit"], Kind::Fps(0)),
    ("gi", &["sg.globalilluminationquality"], Kind::Level(UNREAL)),
    ("shadows", &["sg.shadowquality"], Kind::Level(UNREAL)),
    ("reflections", &["sg.reflectionquality"], Kind::Level(UNREAL)),
    ("effects", &["sg.effectsquality"], Kind::Level(UNREAL)),
    ("post", &["sg.postprocessquality"], Kind::Level(UNREAL)),
    ("foliage", &["sg.foliagequality"], Kind::Level(UNREAL)),
    ("view_distance", &["sg.viewdistancequality"], Kind::Level(UNREAL)),
    ("textures", &["sg.texturequality"], Kind::Level(UNREAL)),
];

/* Which game, which file */

struct Folders {
    local: PathBuf,
    roaming: PathBuf,
    documents: PathBuf,
    home: PathBuf,
    steam: Option<PathBuf>,
    /// Kuro's own: copies of the files it changed.
    kept: PathBuf,
}

/// The settings file of an Unreal game: `<Local>\<project>\Saved\Config\…`.
fn unreal_file(f: &Folders, project: &str) -> Option<PathBuf> {
    let config = f.local.join(project).join(r"Saved\Config");
    newest(["WindowsClient", "WindowsNoEditor", "Windows", "WinGDK"].map(|w| config.join(w).join("GameUserSettings.ini")))
}

/// The Unreal project of a game: the folder with both its programs and its content.
fn unreal_project(install: &Path) -> Option<String> {
    let found = |dir: &Path| {
        subfolders(dir)
            .into_iter()
            .find(|d| d.join("Content").is_dir() && d.join("Binaries").is_dir() && !d.ends_with("Engine"))
            .and_then(|d| Some(d.file_name()?.to_string_lossy().into_owned()))
    };
    found(install).or_else(|| ["WindowsNoEditor", "WindowsClient", "Windows"].iter().find_map(|d| found(&install.join(d))))
}

/// "VALORANT™" and "valorant" are the same.
fn plain(name: &str) -> String {
    name.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn load(path: Option<PathBuf>, parse: impl Fn(&str) -> Saved) -> Saved {
    path.and_then(|p| read_text(&p)).map(|t| parse(&t)).unwrap_or_default()
}

/// The advice, and the files it can be written in.
struct Found {
    tips: GameTips,
    sources: Vec<Source>,
}

/// None: Kuro has nothing to say about this game.
fn tips_for(game: &Game, goal: Option<Goal>, pc: &Pc, f: &Folders) -> Option<Found> {
    let (name, appid) = (plain(&game.name), game.appid.as_deref().unwrap_or_default());
    let is = |id: &str, names: &[&str]| (!id.is_empty() && appid == id) || names.contains(&name.as_str());
    let install = game.install_dir.as_deref().map(Path::new);
    let (fast, nice) = (Goal::Fast, Goal::Nice);
    let advice = |default: Goal| Advice { pc, goal: goal.unwrap_or(default), tips: Vec::new() };
    let done = |a: Advice, menu: &'static str, read: bool, files: Vec<(Option<PathBuf>, Format, &'static [Entry])>| {
        let mut tips = a.tips;
        let sources: Vec<Source> =
            files.into_iter().filter_map(|(path, format, table)| Some(Source { path: path?, format, table })).collect();
        let saved: Vec<(Source, Saved)> = sources.iter().map(|s| (s.clone(), load(Some(s.path.clone()), |t| s.format.parse(t)))).collect();
        for tip in tips.iter_mut().filter(|t| t.change) {
            tip.write = game_settings::can_write(&saved, tip.id, &tip.best);
        }
        // What to change first, the heaviest at the top, then the rest.
        tips.sort_by_key(|t| (!t.change, !t.big));
        let applied = game_settings::has_changes(&f.kept, &game.id);
        (!tips.is_empty()).then(|| Found {
            tips: GameTips { game_id: game.id.clone(), name: game.name.clone(), menu, goal: a.goal, read, applied, tips },
            sources,
        })
    };

    if is("730", &["counter strike 2", "counterstrike 2"]) {
        let cfg = newest(subfolders(&f.steam.as_ref()?.join("userdata")).into_iter().map(|u| u.join(r"730\local\cfg\cs2_video.txt")));
        let machine = cfg.as_ref().map(|c| c.with_file_name("cs2_machine_convars.vcfg"));
        let files = vec![(cfg.clone(), Format::Quoted, CS2_VIDEO), (machine.clone().filter(|m| m.is_file()), Format::Quoted, CS2_MACHINE)];
        let (video, machine) = (load(cfg, quoted), load(machine, quoted));
        let mut a = advice(fast);
        cs2(&mut a, &video, &machine);
        return done(a, "video", !video.is_empty(), files);
    }
    if is("2357570", &["overwatch", "overwatch 2"]) {
        let file = Some(f.documents.join(r"Overwatch\Settings\Settings_v0.ini"));
        let saved = load(file.clone(), ini);
        let mut a = advice(fast);
        overwatch(&mut a, &saved);
        return done(a, "video", !saved.is_empty(), vec![(file, Format::Ini, OVERWATCH)]);
    }
    if is("", &["valorant"]) {
        let players = subfolders(&f.local.join(r"VALORANT\Saved\Config"));
        // One folder per account: the one played last.
        let player = players
            .into_iter()
            .filter_map(|p| Some((last_modified(&p.join(r"Windows\RiotUserSettings.ini"))?, p)))
            .max()
            .map(|(_, p)| p);
        let riot = load(player.as_ref().map(|p| p.join(r"Windows\RiotUserSettings.ini")), ini);
        let unreal = load(player.as_ref().map(|p| p.join(r"WindowsClient\GameUserSettings.ini")), ini);
        let mut a = advice(fast);
        valorant(&mut a, &unreal, &riot);
        return done(a, "video", !riot.is_empty(), Vec::new());
    }
    if is("", &["fortnite"]) {
        let file = unreal_file(f, "FortniteGame");
        let saved = load(file.clone(), ini);
        let mut a = advice(fast);
        fortnite(&mut a, &saved);
        return done(a, "video", !saved.is_empty(), vec![(file, Format::Ini, FORTNITE)]);
    }
    if is("1172470", &["apex legends"]) {
        let file = Some(f.home.join(r"Saved Games\Respawn\Apex\local\videoconfig.txt"));
        let saved = load(file.clone(), quoted);
        let mut a = advice(fast);
        apex(&mut a, &saved);
        return done(a, "video", !saved.is_empty(), vec![(file, Format::Quoted, APEX)]);
    }
    if is("", &["league of legends"]) {
        let saved = load(install.and_then(|d| newest([d.join(r"Config\game.cfg"), d.parent()?.join(r"Config\game.cfg")])), ini);
        let mut a = advice(fast);
        league(&mut a, &saved);
        return done(a, "video", !saved.is_empty(), Vec::new());
    }
    if is("271590", &["grand theft auto v", "grand theft auto v legacy", "gta v", "gta 5"]) {
        let file = Some(f.documents.join(r"Rockstar Games\GTA V\settings.xml"));
        let saved = load(file.clone(), xml);
        let mut a = advice(nice);
        gta5(&mut a, &saved);
        return done(a, "graphics", !saved.is_empty(), vec![(file, Format::Xml, GTA5)]);
    }
    if is("1174180", &["red dead redemption 2"]) {
        let saved = load(Some(f.documents.join(r"Rockstar Games\Red Dead Redemption 2\Settings\system.xml")), xml);
        let mut a = advice(nice);
        rdr2(&mut a, &saved);
        return done(a, "graphics", !saved.is_empty(), Vec::new());
    }
    if is("", &["minecraft", "minecraft java edition", "minecraft launcher"]) {
        let file = Some(f.roaming.join(r".minecraft\options.txt"));
        let saved = load(file.clone(), colons);
        let mut a = advice(fast);
        minecraft(&mut a, &saved);
        return done(a, "video", !saved.is_empty(), vec![(file, Format::Colons, MINECRAFT)]);
    }
    if is("", &["roblox"]) {
        let files = std::fs::read_dir(f.local.join("Roblox")).into_iter().flatten().flatten().map(|e| e.path());
        let file = newest(files.filter(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            name.starts_with("GlobalBasicSettings_") && name.ends_with(".xml") && !name.contains("Studio")
        }));
        let saved = load(file.clone(), roblox_xml);
        if !saved.contains_key("frameratecap") {
            return None;
        }
        let mut a = advice(fast);
        roblox(&mut a, &saved);
        return done(a, "video", true, vec![(file, Format::Roblox, ROBLOX)]);
    }
    if is("252950", &["rocket league"]) {
        let mut a = advice(fast);
        rocket_league(&mut a);
        return done(a, "video", false, Vec::new());
    }
    if is("359550", &["tom clancys rainbow six siege", "rainbow six siege", "tom clancys rainbow six siege x"]) {
        let mut a = advice(fast);
        rainbow_six(&mut a);
        return done(a, "graphics", false, Vec::new());
    }
    if is("1091500", &["cyberpunk 2077"]) {
        let mut a = advice(nice);
        cyberpunk(&mut a);
        return done(a, "graphics", false, Vec::new());
    }
    let file = install.and_then(unreal_project).and_then(|p| unreal_file(f, &p));
    let saved = load(file.clone(), ini);
    let marvel = is("2767030", &["marvel rivals"]);
    if saved.is_empty() && !marvel {
        return None;
    }
    let own = saved.contains_key("rtxgiquality");
    let mut a = advice(if own || marvel { fast } else { nice });
    if own {
        embark(&mut a, &saved);
    }
    if !saved.is_empty() {
        unreal(&mut a, &saved);
    }
    if marvel {
        marvel_rivals(&mut a);
    }
    // Nothing but a frame limit that is fine: not worth a line.
    if !marvel && !a.tips.iter().any(|t| t.change || t.id != "frame_limit") {
        return None;
    }
    let mut found = done(a, "graphics", !saved.is_empty(), vec![(file, Format::Ini, ANY_UNREAL)])?;
    // These two word their lighting themselves: not the line of the engine.
    for tip in found.tips.tips.iter_mut().filter(|t| own && t.id == "gi") {
        tip.write = false;
    }
    Some(found)
}

/// `<int name="FramerateCap">240</int>`.
pub fn roblox_xml(text: &str) -> Saved {
    text.lines()
        .filter_map(|l| {
            let (_, rest) = l.split_once("name=\"")?;
            let (name, rest) = rest.split_once("\">")?;
            Some((name.to_lowercase(), rest.split('<').next()?.to_string()))
        })
        .collect()
}

fn folders(app: &AppHandle) -> Option<Folders> {
    let p = app.path();
    Some(Folders {
        local: p.local_data_dir().ok()?,
        roaming: p.data_dir().ok()?,
        documents: p.document_dir().ok()?,
        home: p.home_dir().ok()?,
        steam: crate::steam_local::detect_steam_path(),
        kept: p.app_config_dir().ok()?.join("game-settings"),
    })
}

/// Advice for one game, on its page.
#[tauri::command(async)]
pub fn get_game_tips(app: AppHandle, game_id: String, goal: Option<Goal>) -> Option<GameTips> {
    let game = crate::commands::get_games_cached(&app).into_iter().find(|g| g.id == game_id)?;
    tips_for(&game, goal, &Pc::read(), &folders(&app)?).map(|f| f.tips)
}

fn closed_game(app: &AppHandle, game_id: &str) -> Result<Game, String> {
    let game = crate::commands::get_games_cached(app)
        .into_iter()
        .find(|g| g.id == game_id)
        .ok_or_else(|| crate::tr!("Jeu introuvable", "Game not found"))?;
    // It would write its own settings over these when it closes.
    let folder = game.install_dir.as_deref().map(Path::new);
    let of_game = |p: &crate::proc_scan::ProcLite| {
        folder.is_some_and(|d| p.exe.as_deref().is_some_and(|e| e.starts_with(d)))
            || (plain(&game.name).starts_with("minecraft") && ["javaw.exe", "java.exe"].contains(&p.name.as_str()))
            || (plain(&game.name) == "roblox" && p.name.starts_with("robloxplayer"))
    };
    let open = crate::commands::collect_running_games_and_pids(app).0.iter().any(|id| id == game_id);
    if open || crate::proc_scan::processes().iter().any(of_game) {
        return Err(crate::tr!("Fermez d'abord {}.", "Close {} first.", game.name));
    }
    Ok(game)
}

/// Writes the advice the player has just accepted, by its codes.
#[tauri::command(async)]
pub fn apply_game_tips(app: AppHandle, game_id: String, goal: Option<Goal>, ids: Vec<String>) -> Result<Option<GameTips>, String> {
    let game = closed_game(&app, &game_id)?;
    let (pc, Some(f)) = (Pc::read(), folders(&app)) else { return Ok(None) };
    let Some(found) = tips_for(&game, goal, &pc, &f) else { return Ok(None) };
    let chosen: Vec<(&str, &str)> =
        found.tips.tips.iter().filter(|t| t.write && ids.iter().any(|i| i == t.id)).map(|t| (t.id, t.best.as_str())).collect();
    game_settings::apply(&f.kept, &game_id, &found.sources, &chosen)?;
    Ok(tips_for(&game, goal, &pc, &f).map(|f| f.tips))
}

/// Puts the game's settings back as they were before Kuro.
#[tauri::command(async)]
pub fn undo_game_tips(app: AppHandle, game_id: String, goal: Option<Goal>) -> Result<Option<GameTips>, String> {
    let game = closed_game(&app, &game_id)?;
    let Some(f) = folders(&app) else { return Ok(None) };
    game_settings::undo(&f.kept, &game_id)?;
    Ok(tips_for(&game, goal, &Pc::read(), &f).map(|f| f.tips))
}

/// Every game Kuro has advice for, those with the most to change first.
#[tauri::command(async)]
pub fn get_all_game_tips(app: AppHandle, goals: HashMap<String, Goal>) -> Vec<GameTips> {
    let Some(f) = folders(&app) else { return Vec::new() };
    let pc = Pc::read();
    let mut out: Vec<GameTips> = crate::commands::get_games_cached(&app)
        .iter()
        .filter(|g| g.install_dir.is_some() || g.exe_path.is_some())
        .filter_map(|g| tips_for(g, goals.get(&g.id).copied(), &pc, &f).map(|f| f.tips))
        .collect();
    out.sort_by_key(|g| (std::cmp::Reverse(g.tips.iter().filter(|t| t.change).count()), !g.read, g.name.to_lowercase()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(laptop: bool) -> Pc {
        Pc { hz: 180, vram_gb: 8, nvidia: true, laptop, threads: 16 }
    }

    fn with(goal: Goal, pc: &Pc, f: impl FnOnce(&mut Advice)) -> Vec<Tip> {
        let mut a = Advice { pc, goal, tips: Vec::new() };
        f(&mut a);
        a.tips
    }

    fn tip<'a>(tips: &'a [Tip], id: &str) -> &'a Tip {
        tips.iter().find(|t| t.id == id).unwrap_or_else(|| panic!("{id}: {tips:?}"))
    }

    fn to_change(tips: &[Tip]) -> Vec<&str> {
        tips.iter().filter(|t| t.change).map(|t| t.id).collect()
    }

    #[test]
    fn a_limit_below_the_screen() {
        let limit = |now: Option<u32>, laptop: bool| with(Goal::Fast, &pc(laptop), |a| a.frame_limit(now)).remove(0);
        assert_eq!(limit(Some(120), false), Tip { id: "frame_limit", now: Some("fps:120".into()), best: "fps:180".into(), change: true, big: true, write: false });
        assert!(!limit(Some(177), false).change && !limit(Some(0), false).change && !limit(Some(400), false).change);
        assert_eq!(limit(Some(0), false).best, "unlimited");
        assert_eq!(limit(Some(0), true).best, "fps:180");
        assert!(!limit(None, true).change);
    }

    #[test]
    fn counter_strike() {
        let video = quoted("\"video.cfg\"\n{\n\t\"setting.mat_vsync\"\t\t\"1\"\n\t\"setting.fullscreen\"\t\"0\"\n\t\"setting.nowindowborder\"\t\"1\"\n\t\"setting.msaa_samples\"\t\"8\"\n\t\"setting.r_low_latency\"\t\"0\"\n\t\"setting.videocfg_shadow_quality\"\t\"0\"\n}\n");
        let machine = quoted("\t\t\"fps_max_ui$2\"\t\t\"60\"\n\t\t\"fps_max\"\t\t\"444.919006\"\n");
        let tips = with(Goal::Fast, &pc(false), |a| cs2(a, &video, &machine));
        assert_eq!(to_change(&tips), ["vsync", "reflex", "fullscreen", "msaa"]);
        assert_eq!(tip(&tips, "msaa").now.as_deref(), Some("x8"));
        assert_eq!(tip(&tips, "reflex").best, "on_boost");
        assert_eq!(tip(&tips, "frame_limit").now.as_deref(), Some("fps:444"));
        assert_eq!(tip(&tips, "ao").now, None);
    }

    #[test]
    fn valorant_only_saves_changes() {
        let riot = ini("[Settings]\nEAresBoolSettingName::MultithreadedRenderingEnabled=False\nEAresBoolSettingName::LimitFramerateAlways=True\nEAresFloatSettingName::MaxFramerateAlways=180.000000\nEAresBoolSettingName::DisableDistortion=True\n");
        let tips = with(Goal::Fast, &pc(true), |a| valorant(a, &ini("bUseVSync=False\nFullscreenMode=0"), &riot));
        assert_eq!(to_change(&tips), ["multithread"]);
        assert_eq!(tip(&tips, "distortion").now.as_deref(), Some("off"));
        // No limit written down: none.
        let tips = with(Goal::Fast, &pc(true), |a| valorant(a, &Saved::new(), &ini("a=b")));
        assert_eq!(tip(&tips, "frame_limit").now.as_deref(), Some("unlimited"));
    }

    #[test]
    fn rockstar_files() {
        let v = xml("<?xml version=\"1.0\"?>\n<Settings>\n  <volumetricsQuality>kSettingLevel_Ultra</volumetricsQuality>\n  <msaa value=\"0\" />\n  <textureQuality>kSettingLevel_Medium</textureQuality>\n  <ReflexSettings>kSettingReflex_Off</ReflexSettings>\n</Settings>");
        let tips = with(Goal::Nice, &pc(true), |a| rdr2(a, &v));
        assert_eq!(to_change(&tips), ["reflex", "volumetric", "textures"]);
        assert_eq!(tip(&tips, "textures").best, "high");
        // Good looks: V-Sync is a matter of taste.
        assert!(!tips.iter().any(|t| t.id == "vsync"));
    }

    #[test]
    fn unreal_games() {
        let v = ini("[/Script/Engine.GameUserSettings]\nbUseVSync=True\nFrameRateLimit=60.000000\n[ScalabilityGroups]\nsg.GlobalIlluminationQuality=3\nsg.ShadowQuality=2\nsg.TextureQuality=4\n");
        let tips = with(Goal::Nice, &pc(false), |a| unreal(a, &v));
        assert_eq!(to_change(&tips), ["frame_limit", "gi", "textures"]);
        assert_eq!(tip(&tips, "gi").now.as_deref(), Some("epic"));
        let tips = with(Goal::Fast, &pc(false), |a| { embark(a, &ini("RTXGIQuality=DynamicEpic\nNvReflexMode=Enabled")); unreal(a, &v) });
        assert_eq!(tips.iter().filter(|t| t.id == "gi").count(), 1);
        assert_eq!(tip(&tips, "gi").best, "static");
    }

    #[test]
    fn minecraft_and_roblox() {
        let tips = with(Goal::Fast, &pc(false), |a| minecraft(a, &colons("maxFps:260\nenableVsync:true\nrenderDistance:24\nentityShadows:true")));
        assert_eq!(to_change(&tips), ["vsync", "render_distance", "entity_shadows"]);
        let v = roblox_xml("   <int name=\"FramerateCap\">60</int>");
        assert_eq!(to_change(&with(Goal::Fast, &pc(false), |a| roblox(a, &v))), ["frame_limit"]);
    }

    #[test]
    fn utf16_files() {
        let path = std::env::temp_dir().join(format!("kuro-tips-{}.ini", std::process::id()));
        let bytes: Vec<u8> = [0xff, 0xfe].into_iter().chain("bUseVSync=True\r\n".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        std::fs::write(&path, bytes).unwrap();
        let saved = load(Some(path.clone()), ini);
        std::fs::remove_file(path).unwrap();
        assert_eq!(flag(&saved, "busevsync"), Some(true));
    }

    fn folders_here() -> Folders {
        let var = |name: &str| PathBuf::from(std::env::var_os(name).unwrap());
        Folders {
            local: var("LOCALAPPDATA"),
            roaming: var("APPDATA"),
            documents: var("USERPROFILE").join("Documents"),
            home: var("USERPROFILE"),
            steam: crate::steam_local::detect_steam_path(),
            kept: std::env::temp_dir().join("kuro-none"),
        }
    }

    /// Every advice of every game here, written in copies of the real files,
    /// then undone: the copies must come back to the last byte.
    #[test]
    #[ignore]
    fn copies_of_this_pc_there_and_back() {
        let folder = std::env::temp_dir().join(format!("kuro-copies-{}", std::process::id()));
        let (f, real) = (folders_here(), Pc::read());
        let mut written = std::collections::BTreeSet::new();
        for game in crate::commands::games_on_this_pc() {
            for (goal, hz, vram_gb) in [(Goal::Fast, 240, 2), (Goal::Nice, 30, 24)] {
                let pc = Pc { hz, vram_gb, ..real.clone() };
                let Some(found) = tips_for(&game, Some(goal), &pc, &f) else { continue };
                let mut sources = Vec::new();
                for (n, source) in found.sources.iter().enumerate().filter(|(_, s)| s.path.is_file()) {
                    let place = folder.join(format!("{}-{n}", sources.len()));
                    std::fs::create_dir_all(&place).unwrap();
                    let path = place.join(source.path.file_name().unwrap());
                    std::fs::copy(&source.path, &path).unwrap();
                    sources.push((source.path.clone(), Source { path, ..source.clone() }));
                }
                let copies: Vec<Source> = sources.iter().map(|(_, s)| s.clone()).collect();
                let all: Vec<(&str, &str)> = found.tips.tips.iter().map(|t| (t.id, t.best.as_str())).collect();
                let count = game_settings::apply(&folder.join("kuro"), &game.id, &copies, &all).unwrap();
                for (original, copy) in &sources {
                    let (before, after) = (read_text(original).unwrap(), read_text(&copy.path).unwrap());
                    assert_eq!(before.lines().count(), after.lines().count());
                    for (a, b) in before.lines().zip(after.lines()).filter(|(a, b)| a != b) {
                        println!("{} {goal:?}: {} -> {}", game.name, a.trim(), b.trim());
                        written.insert(copy.path.file_name().unwrap().to_owned());
                    }
                }
                assert_eq!(game_settings::undo(&folder.join("kuro"), &game.id), Ok(count));
                for (original, copy) in &sources {
                    assert_eq!(std::fs::read(original).unwrap(), std::fs::read(&copy.path).unwrap(), "{}", game.name);
                }
            }
        }
        println!("files tried: {written:?}");
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// What this PC answers. Reads only.
    #[test]
    #[ignore]
    fn this_pc() {
        let f = folders_here();
        let pc = Pc::read();
        println!("{pc:?}");
        for game in crate::commands::games_on_this_pc() {
            let Some(t) = tips_for(&game, None, &pc, &f).map(|f| f.tips) else {
                println!("-- {} ({})", game.name, game.source);
                continue;
            };
            println!("== {} ({}) {:?} read={}", t.name, game.source, t.goal, t.read);
            for tip in &t.tips {
                println!("   {} {}: {} -> {}", if tip.write { "W!" } else if tip.change { "!!" } else { "  " }, tip.id, tip.now.as_deref().unwrap_or("?"), tip.best);
            }
        }
    }

    #[test]
    fn names() {
        assert_eq!(plain("VALORANT™"), "valorant");
        assert_eq!(plain("Tom Clancy's Rainbow Six® Siege X"), "tom clancys rainbow six siege x");
    }
}
