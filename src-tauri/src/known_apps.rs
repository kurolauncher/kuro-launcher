//! Programs Kuro can explain: what they are, and whether a player needs them
//! open or started with Windows. Anything not listed here is shown as unknown
//! and is never ticked for the player.

use serde::Serialize;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Browser,
    Launcher,
    /// Keeps a folder in sync.
    Cloud,
    /// Only looks for updates of another program.
    Updater,
    /// Mouse, keyboard and lighting software.
    Peripheral,
    /// Records games, like Kuro does.
    Recorder,
    Wallpaper,
    Chat,
    Music,
    Assistant,
    /// "PC booster": does the same job as Kuro.
    Optimizer,
    /// Links a phone to the PC.
    Phone,
    Tool,
    /// Sound, graphics, security, anti-cheat.
    Essential,
    Unknown,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Advice {
    /// Useless while playing (or at startup).
    Off,
    /// Depends on the player.
    Choice,
    Keep,
}

pub struct Known {
    pub label: &'static str,
    /// Program names, lowercase.
    pub exes: &'static [&'static str],
    /// Part of the folder it runs from, lowercase ("" : any).
    pub dir: &'static str,
    /// Lowercase start of its startup entry, when the program itself can't be read.
    pub entry: &'static str,
    pub kind: Kind,
    pub close: Advice,
    pub startup: Advice,
}

const fn k(
    label: &'static str,
    exes: &'static [&'static str],
    dir: &'static str,
    entry: &'static str,
    kind: Kind,
    close: Advice,
    startup: Advice,
) -> Known {
    Known { label, exes, dir, entry, kind, close, startup }
}

use Advice::{Choice, Keep, Off};
use Kind::*;

pub const KNOWN: &[Known] = &[
    k("Google Chrome", &["chrome.exe"], r"\google\chrome\", "googlechromeautolaunch", Browser, Off, Off),
    k("Microsoft Edge", &["msedge.exe"], r"\microsoft\edge\", "microsoftedgeautolaunch", Browser, Off, Off),
    k("Firefox", &["firefox.exe"], "mozilla firefox", "mozilla-firefox", Browser, Off, Off),
    k("Opera", &["opera.exe", "launcher.exe"], r"\opera", "opera stable", Browser, Off, Off),
    k("Opera", &["browser_assistant.exe"], r"\opera", "opera browser assistant", Updater, Off, Off),
    k("Brave", &["brave.exe"], r"\brave-browser\", "bravesoftware", Browser, Off, Off),
    k("Vivaldi", &["vivaldi.exe"], r"\vivaldi\", "vivaldi", Browser, Off, Off),
    k("Comet", &["comet.exe"], r"\perplexity\", "comet", Browser, Off, Off),
    k("Steam", &["steam.exe", "steamwebhelper.exe", "steamservice.exe"], "steam", "steam", Launcher, Choice, Off),
    k("Epic Games", &["epicgameslauncher.exe", "epicwebhelper.exe"], r"\epic games\launcher\", "epicgameslauncher", Launcher, Off, Off),
    k("EA App", &["eadesktop.exe", "ealauncher.exe", "eabackgroundservice.exe"], r"\ea desktop\", "eadm", Launcher, Off, Off),
    k("Ubisoft Connect", &["upc.exe", "ubisoftconnect.exe", "uplaywebcore.exe"], "ubisoft", "ubisoft", Launcher, Off, Off),
    k("Battle.net", &["battle.net.exe"], r"\battle.net\", "battle.net", Launcher, Off, Off),
    k("GOG Galaxy", &["galaxyclient.exe", "galaxyclient helper.exe"], r"\gog galaxy\", "goggalaxy", Launcher, Off, Off),
    k("Rockstar", &["launcher.exe", "rockstarservice.exe"], r"\rockstar games\launcher\", "rockstar", Launcher, Off, Off),
    k("Riot Client", &["riotclientservices.exe", "riot client.exe"], r"\riot client\", "riotclient", Launcher, Keep, Off),
    k("HoYoPlay", &["hyp.exe", "hoyoplay.exe"], "hoyoplay", "hyp", Launcher, Off, Off),
    k("Xbox", &["xboxpcapp.exe", "xboxpctray.exe"], r"\windowsapps\", "microsoft.gamingapp", Launcher, Off, Off),
    k("Roblox", &["robloxplayerbeta.exe", "robloxplayerlauncher.exe"], "roblox", "robloxplayer", Launcher, Choice, Off),
    k("Lunar Client", &["lunar client.exe"], "", "lunar client", Launcher, Off, Off),
    k("CurseForge", &["curseforge.exe"], "", "electron.app.curseforge", Launcher, Off, Off),
    k("OneDrive", &["onedrive.exe"], "onedrive", "onedrive", Cloud, Choice, Choice),
    k("Google Drive", &["googledrivefs.exe"], "drive file stream", "googledrivefs", Cloud, Choice, Choice),
    k("Dropbox", &["dropbox.exe"], "dropbox", "dropbox", Cloud, Choice, Choice),
    k("MEGA", &["megasync.exe"], "mega", "megasync", Cloud, Choice, Choice),
    k("iCloud", &["icloudservices.exe", "iclouddrive.exe", "icloudhome.exe"], "icloud", "icloud", Cloud, Choice, Choice),
    k("TeraBox", &["terabox.exe", "teraboxwebservice.exe", "teraboxhost.exe"], "terabox", "terabox", Cloud, Off, Off),
    k("Adobe Creative Cloud", &["creative cloud.exe", "ccxprocess.exe", "adobe desktop service.exe", "coresync.exe", "cclibrary.exe", "creative cloud helper.exe"], "adobe", "ccxprocess", Updater, Off, Off),
    k("Adobe Creative Cloud", &[], "", "adobe ccxprocess", Updater, Off, Off),
    k("Adobe Acrobat", &["adobecollabsync.exe", "acrotray.exe", "adobearm.exe"], "adobe", "adobe acrobat", Updater, Off, Off),
    k("Java", &["jusched.exe", "jucheck.exe"], "java", "sunjavaupdatesched", Updater, Off, Off),
    k("Corsair iCUE", &["icue.exe"], "corsair", "corsair", Peripheral, Choice, Choice),
    k("Logitech G HUB", &["lghub.exe", "lghub_agent.exe", "lghub_system_tray.exe"], "lghub", "lghub", Peripheral, Choice, Choice),
    k("Razer Synapse", &["razer synapse 3.exe", "razer synapse.exe", "razerappengine.exe"], "razer", "razer synapse", Peripheral, Choice, Choice),
    k("SteelSeries GG", &["steelseriesgg.exe", "steelseriesggclient.exe", "steelseriesengine.exe"], "steelseries", "steelseriesgg", Peripheral, Choice, Choice),
    k("Armoury Crate", &["armourycrate.exe", "armourycrate.usersessionhelper.exe", "armouryswagent.exe"], "armoury", "armoury", Peripheral, Choice, Choice),
    k("NZXT CAM", &["nzxt cam.exe"], "nzxt", "nzxt", Peripheral, Choice, Choice),
    k("SignalRGB", &["signalrgb.exe", "signalrgblauncher.exe"], "", "signalrgb", Peripheral, Choice, Choice),
    k("AJAZZ", &[], "", "ajazz", Peripheral, Choice, Choice),
    k("Medal", &["medal.exe", "medalencoder.exe"], "medal", "medal", Recorder, Off, Off),
    k("Overwolf", &["overwolf.exe", "overwolfbrowser.exe", "overwolfhelper.exe", "overwolfhelper64.exe"], "overwolf", "overwolf", Recorder, Off, Off),
    k("Outplayed", &["outplayed.exe"], "", "outplayed", Recorder, Off, Off),
    k("Powder", &["powder.exe"], "", "powder", Recorder, Off, Off),
    k("Wallpaper Engine", &["wallpaper32.exe", "wallpaper64.exe", "wallpaperservice32.exe"], "wallpaper_engine", "wallpaperengine", Wallpaper, Choice, Choice),
    k("Lively Wallpaper", &["lively.exe"], "", "lively", Wallpaper, Choice, Choice),
    k("Discord", &["discord.exe", "discordptb.exe", "discordcanary.exe"], "discord", "discord", Chat, Keep, Choice),
    k("Microsoft Teams", &["teams.exe", "ms-teams.exe"], "teams", "msteams", Chat, Off, Off),
    k("Slack", &["slack.exe"], "slack", "slack", Chat, Choice, Choice),
    k("Zoom", &["zoom.exe"], "zoom", "zoom", Chat, Choice, Off),
    k("Skype", &["skype.exe"], "skype", "skype", Chat, Choice, Off),
    k("WhatsApp", &["whatsapp.exe", "whatsapp.root.exe"], "whatsapp", "5319275a.whatsapp", Chat, Choice, Choice),
    k("Telegram", &["telegram.exe"], "telegram", "telegram", Chat, Choice, Choice),
    k("Spotify", &["spotify.exe"], "spotify", "spotify", Music, Choice, Off),
    k("Deezer", &["deezer.exe"], "deezer", "deezer", Music, Choice, Off),
    k("Claude", &["claude.exe"], "claude", "claude", Assistant, Choice, Choice),
    k("ChatGPT", &["chatgpt.exe"], "openai", "openai.chatgpt", Assistant, Choice, Choice),
    k("Codex", &["codex.exe"], "openai", "openai.codex", Assistant, Choice, Choice),
    k("Copilot", &["copilot.exe", "m365copilot.exe"], r"\windowsapps\", "microsoft.copilot", Assistant, Choice, Off),
    k("Copilot", &[], "", "microsoft.microsoftofficehub", Assistant, Choice, Off),
    k("Ollama", &["ollama.exe", "ollama app.exe"], "ollama", "ollama", Assistant, Choice, Off),
    k("Razer Cortex", &["razercortex.exe"], "razer", "razercortex", Optimizer, Off, Off),
    k("CCleaner", &["ccleaner64.exe", "ccleaner.exe"], "ccleaner", "ccleaner", Optimizer, Off, Off),
    k("Advanced SystemCare", &["asc.exe", "asctray.exe"], "iobit", "advanced systemcare", Optimizer, Off, Off),
    k("Driver Booster", &["driverbooster.exe"], "iobit", "driver booster", Optimizer, Off, Off),
    k("Wise Game Booster", &["wisegamebooster.exe"], "wise", "wise game", Optimizer, Off, Off),
    k("Phone Link", &["phoneexperiencehost.exe", "yourphoneappproxy.exe"], r"\windowsapps\", "microsoft.yourphone", Phone, Off, Off),
    k("Phone Link", &["crossdeviceservice.exe"], r"\windowsapps\", "microsoftwindows.crossdevice", Phone, Off, Off),
    k("Docker Desktop", &["docker desktop.exe", "com.docker.backend.exe", "com.docker.build.exe"], "docker", "docker desktop", Tool, Choice, Off),
    k("Figma", &["figma_agent.exe"], "figma", "figma agent", Tool, Off, Off),
    k("OneNote", &["onenotem.exe"], "", "envoyer à onenote", Tool, Off, Off),
    k("OneNote", &[], "", "send to onenote", Tool, Off, Off),
    k("Everything", &["everything.exe"], "everything", "everything", Tool, Choice, Choice),
    k("Windows Terminal", &[], "", "microsoft.windowsterminal", Tool, Choice, Choice),
    // Left alone, and said so.
    k("Windows Security", &["securityhealthsystray.exe"], "", "securityhealth", Essential, Keep, Keep),
    k("Riot Vanguard", &["vgtray.exe"], "", "riot vanguard", Essential, Keep, Keep),
    k("Realtek Audio", &["rtkngui64.exe", "ravcpl64.exe", "rtkauduservice64.exe"], "", "rtkaud", Essential, Keep, Keep),
    k("Nahimic", &["nahimicsvc64.exe", "nahimicsvc32.exe"], "", "nahimic", Essential, Keep, Keep),
    k("NVIDIA", &["nvidia app.exe", "nvidia overlay.exe", "nvcontainer.exe", "nvidia broadcast.exe"], "nvidia", "nvidia", Essential, Keep, Keep),
    k("Intel Graphics", &["igfxem.exe", "intelgraphicssoftware.exe"], "intel", "intel", Essential, Keep, Keep),
    k("AMD Software", &["radeonsoftware.exe", "amdrsserv.exe", "cncmd.exe"], "amd", "amd", Essential, Keep, Keep),
    k("Microsoft Defender", &[], "", "microsoft.6365217ce6eb4", Essential, Keep, Keep),
    k("Avast", &["avastui.exe", "avlaunch.exe"], "", "avastui", Essential, Keep, Keep),
    k("MSI Afterburner", &["msiafterburner.exe", "rtss.exe"], "", "msiafterburner", Essential, Keep, Keep),
    k("OBS Studio", &["obs64.exe"], "", "obs", Essential, Keep, Keep),
];

/// From where the program runs.
pub fn by_path(path: &str) -> Option<&'static Known> {
    let path = path.replace('/', "\\").to_lowercase();
    let name = path.rsplit('\\').next().unwrap_or(&path);
    KNOWN.iter().find(|a| a.exes.contains(&name) && path.contains(a.dir))
}

/// From the name of a startup entry, when its program said nothing.
pub fn by_entry(name: &str) -> Option<&'static Known> {
    let name = name.to_lowercase();
    KNOWN.iter().find(|a| !a.entry.is_empty() && name.starts_with(a.entry))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_programs() {
        let label = |p: &str| by_path(p).map(|a| a.label);
        assert_eq!(label(r"C:\Program Files\Google\Chrome\Application\chrome.exe"), Some("Google Chrome"));
        assert_eq!(label(r"C:\Program Files\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe"), Some("Epic Games"));
        // VALORANT ships its own program with the same name: not the launcher.
        assert_eq!(label(r"D:\Riot Games\VALORANT\live\EpicWebHelper.exe"), None);
        assert_eq!(label(r"D:\Games\Foo\launcher.exe"), None);
        assert_eq!(by_entry("GoogleChromeAutoLaunch_A7C5DA").map(|a| a.label), Some("Google Chrome"));
        assert_eq!(by_entry("Sonos").map(|a| a.label), None);
    }

    #[test]
    fn the_list_is_usable() {
        for a in KNOWN {
            assert!(a.exes.iter().all(|e| *e == e.to_lowercase() && e.ends_with(".exe")), "{}", a.label);
            assert_eq!(a.dir, a.dir.to_lowercase(), "{}", a.label);
            assert_eq!(a.entry, a.entry.to_lowercase(), "{}", a.label);
            // Essential and "off" never go together.
            assert!(a.kind != Essential || (a.close == Keep && a.startup == Keep), "{}", a.label);
        }
    }
}
