//! One game, one entry. Some games are listed twice by the launchers: Epic's
//! content packs next to their game, or a game Epic sells but its publisher's
//! launcher runs (VALORANT). Play time was counted once per entry. This finds
//! the extra entries and merges what was saved under them into the real game.

use std::collections::HashMap;

use crate::models::AppSettings;

/// Two sessions of the same game started this close together are one session
/// that was written twice.
const SAME_SESSION_SECS: u64 = 120;

fn is_known(settings: &AppSettings, id: &str) -> bool {
    settings.game_daily_playtime.contains_key(id)
        || settings.game_last_played.contains_key(id)
        || settings.tracked_sessions.iter().any(|s| s.game_id == id)
        || settings.favorites.iter().any(|f| f == id)
        || settings.home_hidden.iter().any(|f| f == id)
        || settings.home_shown.iter().any(|f| f == id)
        || settings.discord_hidden.iter().any(|f| f == id)
        || settings.discord_shown.iter().any(|f| f == id)
        || settings.collections.iter().any(|c| c.game_ids.iter().any(|g| g == id))
}

/// Whether `merge` has anything to do (checked before taking the settings lock).
pub fn needs_merge(settings: &AppSettings, extras: &HashMap<String, String>) -> bool {
    extras.keys().any(|id| is_known(settings, id))
}

/// Moves what is saved under each extra entry to its real game. Both were
/// counted at the same time, so the longer of the two is kept, never the sum.
pub fn merge(settings: &mut AppSettings, extras: &HashMap<String, String>) {
    for (extra, game) in extras {
        if extra == game {
            continue;
        }
        if let Some(days) = settings.game_daily_playtime.remove(extra) {
            let kept = settings.game_daily_playtime.entry(game.clone()).or_default();
            for (date, mins) in days {
                let day = kept.entry(date).or_insert(0);
                *day = (*day).max(mins);
            }
        }
        if let Some(at) = settings.game_last_played.remove(extra) {
            let last = settings.game_last_played.entry(game.clone()).or_insert(0);
            *last = (*last).max(at);
        }

        let (moved, mut kept): (Vec<_>, Vec<_>) =
            std::mem::take(&mut settings.tracked_sessions).into_iter().partition(|s| s.game_id == *extra);
        for mut s in moved {
            let twin = kept
                .iter_mut()
                .find(|k| k.game_id == *game && k.started_at.abs_diff(s.started_at) <= SAME_SESSION_SECS);
            match twin {
                Some(k) => k.duration_mins = k.duration_mins.max(s.duration_mins),
                None => {
                    s.game_id = game.clone();
                    kept.push(s);
                }
            }
        }
        kept.sort_by_key(|s| s.started_at);
        settings.tracked_sessions = kept;

        // The user's choices follow the game...
        let lists = std::iter::once(&mut settings.favorites).chain(settings.collections.iter_mut().map(|c| &mut c.game_ids));
        for list in lists {
            if let Some(at) = list.iter().position(|id| id == extra) {
                if list.contains(game) {
                    list.remove(at);
                } else {
                    list[at] = game.clone();
                }
            }
        }
        // ...except hiding: an extra entry was hidden to get rid of it, not of the game.
        for list in [
            &mut settings.home_hidden,
            &mut settings.home_shown,
            &mut settings.discord_hidden,
            &mut settings.discord_shown,
        ] {
            list.retain(|id| id != extra);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PlaySession;

    fn session(id: &str, at: u64, mins: u32) -> PlaySession {
        PlaySession {
            game_id: id.into(),
            game_name: id.into(),
            date: "2026-12-18".into(),
            start_time: "18:24".into(),
            duration_mins: mins,
            started_at: at,
        }
    }

    #[test]
    fn extra_entries_are_merged_without_losing_or_doubling_time() {
        let mut s = AppSettings::default();
        let day = |m: u32| HashMap::from([("2026-12-18".to_string(), m)]);
        s.game_daily_playtime.insert("game".into(), day(83));
        s.game_daily_playtime.insert("pack".into(), HashMap::from([("2026-12-18".into(), 80), ("2026-12-15".into(), 9)]));
        s.game_daily_playtime.insert("other".into(), day(5));
        s.game_last_played.insert("game".into(), 10);
        s.game_last_played.insert("pack".into(), 20);
        s.tracked_sessions = vec![session("pack", 1000, 37), session("game", 1001, 36), session("pack", 9000, 4), session("other", 1000, 5)];
        s.favorites = vec!["pack".into(), "other".into()];
        s.home_hidden = vec!["pack".into(), "other".into()];

        let extras = HashMap::from([("pack".to_string(), "game".to_string())]);
        assert!(needs_merge(&s, &extras));
        merge(&mut s, &extras);

        assert_eq!(s.game_daily_playtime["game"], HashMap::from([("2026-12-18".into(), 83), ("2026-12-15".into(), 9)]));
        assert_eq!(s.game_daily_playtime["other"], day(5));
        assert_eq!(s.game_last_played["game"], 20);
        let left: Vec<_> = s.tracked_sessions.iter().map(|x| (x.game_id.as_str(), x.started_at, x.duration_mins)).collect();
        assert_eq!(left.len(), 3);
        assert!(left.contains(&("game", 1001, 37)) && left.contains(&("game", 9000, 4)) && left.contains(&("other", 1000, 5)));
        assert_eq!(s.favorites, vec!["game".to_string(), "other".to_string()]);
        assert_eq!(s.home_hidden, vec!["other".to_string()]);
        assert!(!needs_merge(&s, &extras));
    }
}
