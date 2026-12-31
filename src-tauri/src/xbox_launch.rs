//! Starts an Xbox app / Game Pass game by its Windows app id, as the Start
//! menu does. Started by its program alone, a game can miss its sign-in.

use std::path::Path;

use sha2::{Digest, Sha256};
use windows::core::HSTRING;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED};
use windows::Win32::UI::Shell::{ApplicationActivationManager, IApplicationActivationManager, AO_NONE};

/// Value of `name="…"` in one tag.
fn attr(tag: &str, name: &str) -> Option<String> {
    let (_, rest) = tag.split_once(&format!("{name}=\""))?;
    Some(rest.split_once('"')?.0.replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&"))
}

/// Last part of a package family name: the publisher, hashed by Windows.
fn publisher_id(publisher: &str) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghjkmnpqrstvwxyz";
    let bytes: Vec<u8> = publisher.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let hash = Sha256::digest(&bytes);
    // 64 bits and a zero, in 13 groups of 5.
    let bits = hash[..8].iter().fold(0u128, |n, b| n << 8 | u128::from(*b)) << 1;
    (0..13).rev().map(|i| DIGITS[(bits >> (i * 5) & 31) as usize] as char).collect()
}

/// "Package.Family_publisher!App", from the game's own manifest.
fn app_id(manifest: &str) -> Option<String> {
    let tags: Vec<&str> = manifest.split('<').collect();
    let identity = tags.iter().find(|t| t.starts_with("Identity "))?;
    let app = tags.iter().find(|t| t.starts_with("Application "))?;
    // " Name=": not the end of another attribute.
    Some(format!("{}_{}!{}", attr(identity, " Name")?, publisher_id(&attr(identity, " Publisher")?), attr(app, " Id")?))
}

/// False when Windows doesn't know this game (not installed by the Xbox app).
pub fn activate(exe: &Path) -> bool {
    // The program can sit deeper than the manifest.
    let Some(id) = exe
        .ancestors()
        .skip(1)
        .take(5)
        .find_map(|dir| std::fs::read_to_string(dir.join("AppxManifest.xml")).ok())
        .and_then(|xml| app_id(&xml))
    else {
        return false;
    };
    // A thread of its own: COM stays as the caller set it.
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance::<_, IApplicationActivationManager>(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)
            .and_then(|m| m.ActivateApplication(&HSTRING::from(id), &HSTRING::new(), AO_NONE))
            .is_ok()
    })
    .join()
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_id_from_a_real_manifest() {
        let xml = r#"<Package><Identity Name="Microsoft.MinecraftUWP" Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" Version="1.26.7101.0" ProcessorArchitecture="x64" />
            <Applications><Application Id="Game" Executable="GameLaunchHelper.exe">"#;
        assert_eq!(app_id(xml).as_deref(), Some("Microsoft.MinecraftUWP_8wekyb3d8bbwe!Game"));
        assert_eq!(app_id("<Package>"), None);
    }
}
