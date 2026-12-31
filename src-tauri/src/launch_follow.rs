//! Follows a Riot or Battle.net game after PLAY. Kuro asks the client to start
//! the game, and the client can drop that request without a word: it hangs in
//! the tray, or waits for a sign-in in a window nobody sees. So Kuro looks for
//! the game itself, brings the client's window up, asks Riot once more, and
//! says so when nothing came of it.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use crate::launchers_local::{known_external_process_names, launch_riot_through_client};

const CHECK_EVERY: Duration = Duration::from_secs(3);
/// Without the game by then, the client needs a look.
const CLIENT_AFTER: u64 = 24;
/// A second request gets as long as the first one.
const GIVE_UP_AFTER: u64 = 60;

/// Only the last PLAY is followed.
static CURRENT: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, PartialEq)]
enum Step {
    Wait,
    /// Show the client's window, or ask it again when it has none.
    CheckClient,
    GiveUp,
}

fn step(elapsed: u64, client_checked: bool) -> Step {
    if elapsed >= GIVE_UP_AFTER {
        Step::GiveUp
    } else if elapsed >= CLIENT_AFTER && !client_checked {
        Step::CheckClient
    } else {
        Step::Wait
    }
}

/// The client's own processes ("Riot Client.exe" draws Riot's window).
fn is_client(source: &str, name: &str) -> bool {
    match source {
        "battlenet" => name == "battle.net.exe",
        _ => matches!(
            name,
            "riotclientservices.exe" | "riot client.exe" | "riotclientux.exe" | "riotclientuxrender.exe"
        ),
    }
}

fn show_client_window(source: &str) -> bool {
    let pids: HashSet<u32> = crate::proc_scan::processes()
        .iter()
        .filter(|p| is_client(source, &p.name))
        .map(|p| p.pid)
        .collect();
    if pids.is_empty() {
        return false;
    }
    crate::launch_stage::give_way();
    crate::window_focus::focus(&pids, None)
}

pub fn follow(app: AppHandle, id: String, name: String, source: String, exe: Option<String>) {
    let game = known_external_process_names(&id, &name);
    if game.is_empty() {
        return;
    }
    let turn = CURRENT.fetch_add(1, Ordering::Relaxed) + 1;
    std::thread::spawn(move || {
        let started = std::time::Instant::now();
        let mut client_checked = false;
        loop {
            std::thread::sleep(CHECK_EVERY);
            if CURRENT.load(Ordering::Relaxed) != turn {
                return;
            }
            if crate::proc_scan::processes().iter().any(|p| game.contains(&p.name.as_str())) {
                return;
            }
            match step(started.elapsed().as_secs(), client_checked) {
                Step::Wait => {}
                Step::CheckClient => {
                    client_checked = true;
                    // The first request went straight to the game: older
                    // clients only know the way through their page.
                    if source == "riot" {
                        let _ = launch_riot_through_client(&id, exe.as_deref());
                    }
                    // A window in front explains itself: sign-in, update, queue.
                    if show_client_window(&source) {
                        return;
                    }
                }
                Step::GiveUp => {
                    if !show_client_window(&source) {
                        let _ = app.emit("launch-problem", problem(&source, &name));
                    }
                    return;
                }
            }
        }
    });
}

fn problem(source: &str, name: &str) -> String {
    let client = if source == "battlenet" { "Battle.net" } else { "Riot Client" };
    crate::i18n::pick([
        "Erreur : {} n'a pas démarré. Quittez le Riot Client (icône près de l'horloge), rouvrez-le, vérifiez que vous êtes connecté, puis relancez le jeu.",
        "Error: {} did not start. Quit the Riot Client (icon next to the clock), open it again, check that you are signed in, then press Play.",
        "Error: {} no se ha iniciado. Cierra el Riot Client (icono junto al reloj), ábrelo de nuevo, comprueba que has iniciado sesión y vuelve a jugar.",
        "Fehler: {} wurde nicht gestartet. Beende den Riot Client (Symbol neben der Uhr), öffne ihn erneut, prüfe, ob du angemeldet bist, und starte das Spiel noch einmal.",
        "Błąd: {} się nie uruchomiło. Zamknij Riot Client (ikona obok zegara), otwórz go ponownie, sprawdź, czy jesteś zalogowany, i uruchom grę jeszcze raz.",
    ])
    .replace("{}", name)
    .replace("Riot Client", client)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_is_checked_once_then_given_up() {
        assert_eq!(step(3, false), Step::Wait);
        assert_eq!(step(CLIENT_AFTER, false), Step::CheckClient);
        assert_eq!(step(CLIENT_AFTER + 3, true), Step::Wait);
        assert_eq!(step(GIVE_UP_AFTER, true), Step::GiveUp);
    }

    #[test]
    fn message_names_the_game_and_every_riot_game_is_followed() {
        assert!(problem("riot", "VALORANT").contains("VALORANT"));
        assert!(!problem("battlenet", "Diablo IV").contains("Riot"));
        for id in ["riot_valorant", "riot_league_of_legends", "riot_bacon", "riot_lion"] {
            assert!(!known_external_process_names(id, "").is_empty(), "{id}");
        }
    }
}
