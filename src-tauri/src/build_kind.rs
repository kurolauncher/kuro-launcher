//! Which kind of build this is: Stable / Dev come from the version (a Dev
//! build's version has a pre-release part, e.g. 2.1.0-dev.42); Internal is a
//! team build made with `KURO_INTERNAL=1` (npm run dev:internal), the only one
//! where `internal()` features run. See docs/RELEASE_CHANNELS.md.

/// Team-only features: compiled in, but off in every published build.
pub const INTERNAL: bool = option_env!("KURO_INTERNAL").is_some();

pub fn internal() -> bool {
    INTERNAL
}

/// "internal", "dev" or "stable", for the UI badge and diagnostics.
#[tauri::command]
pub fn build_kind(app: tauri::AppHandle) -> String {
    if INTERNAL {
        "internal".into()
    } else if !app.package_info().version.pre.is_empty() {
        "dev".into()
    } else {
        "stable".into()
    }
}
