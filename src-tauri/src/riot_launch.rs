//! Follows a Riot game after PLAY. Kuro asks the Riot Client to start the game,
//! and the client can drop that request without a word: it hangs in the tray,
//! or waits for a sign-in in a window nobody sees. So Kuro looks for the game
//! itself, brings the client's window up, asks once more, and says so when
//! nothing came of it.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use crate::launchers_local::{known_external_process_names, launch_external_launcher_game};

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

/// The Riot Client's own processes ("Riot Client.exe" draws its window).
fn is_client(name: &str) -> bool {
    matches!(
        name,
        "riotclientservices.exe" | "riot client.exe" | "riotclientux.exe" | "riotclientuxrender.exe"
    )
}

fn show_client_window() -> bool {
    let pids: HashSet<u32> = crate::proc_scan::processes()
        .iter()
        .filter(|p| is_client(&p.name))
        .map(|p| p.pid)
        .collect();
    !pids.is_empty() && crate::window_focus::focus(&pids, None)
}

pub fn follow(app: AppHandle, id: String, name: String, exe: Option<String>) {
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
                    // A window in front explains itself: sign-in, update, queue.
                    if show_client_window() {
                        return;
                    }
                    let _ = launch_external_launcher_game(&id, "riot", exe.as_deref(), None);
                }
                Step::GiveUp => {
                    if !show_client_window() {
                        let _ = app.emit("launch-problem", problem(&name));
                    }
                    return;
                }
            }
        }
    });
}

fn problem(name: &str) -> String {
    crate::i18n::pick([
        "Erreur : {} n'a pas démarré. Quittez le Riot Client (icône près de l'horloge), rouvrez-le, vérifiez que vous êtes connecté, puis relancez le jeu.",
        "Error: {} did not start. Quit the Riot Client (icon next to the clock), open it again, check that you are signed in, then press Play.",
        "Error: {} no se ha iniciado. Cierra el Riot Client (icono junto al reloj), ábrelo de nuevo, comprueba que has iniciado sesión y vuelve a jugar.",
        "Fehler: {} wurde nicht gestartet. Beende den Riot Client (Symbol neben der Uhr), öffne ihn erneut, prüfe, ob du angemeldet bist, und starte das Spiel noch einmal.",
        "Błąd: {} się nie uruchomiło. Zamknij Riot Client (ikona obok zegara), otwórz go ponownie, sprawdź, czy jesteś zalogowany, i uruchom grę jeszcze raz.",
    ])
    .replace("{}", name)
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
        assert!(problem("VALORANT").contains("VALORANT"));
        for id in ["riot_valorant", "riot_league_of_legends", "riot_bacon", "riot_lion"] {
            assert!(!known_external_process_names(id, "").is_empty(), "{id}");
        }
    }
}
