import type { Game } from "../types";
import { isToolByDefault } from "./homeVisibility";

const DAY = 86_400;

/** How long the player usually spends on each game, in a day they play it. */
export function usualMinutes(gameDaily: Record<string, Record<string, number>>): Map<string, number> {
  const out = new Map<string, number>();
  for (const [id, days] of Object.entries(gameDaily)) {
    const mins = Object.values(days).filter((m) => m > 0).sort((a, b) => a - b);
    // One day says too little.
    if (mins.length >= 2) out.set(id, mins[Math.floor(mins.length / 2)]);
  }
  return out;
}

/**
 * Games to draw from, each with its number of tickets. `minutes`: free time,
 * null when it doesn't matter. Games left aside for a while come out more often.
 */
export function pickPool(games: Game[], usual: Map<string, number>, minutes: number | null, nowSecs: number) {
  const pool: { game: Game; tickets: number }[] = [];
  for (const game of games) {
    if (isToolByDefault(game)) continue;
    // Steam lists games that aren't installed.
    if (game.source === "steam" && !game.install_dir) continue;
    const typical = usual.get(game.id);
    if (minutes !== null && typical !== undefined && typical > minutes * 1.25) continue;
    const days = game.last_played > 0 ? (nowSecs - game.last_played) / DAY : Infinity;
    let tickets = days < 1 ? 1 : days < 14 ? 2 : 4;
    if (game.is_favorite) tickets += 2;
    pool.push({ game, tickets });
  }
  return pool;
}

/** `random` in [0, 1). Never the same game twice in a row when there is a choice. */
export function draw(pool: { game: Game; tickets: number }[], previousId: string | null, random: number): Game | null {
  const others = pool.filter((p) => p.game.id !== previousId);
  const from = others.length > 0 ? others : pool;
  let left = random * from.reduce((sum, p) => sum + p.tickets, 0);
  for (const p of from) {
    left -= p.tickets;
    if (left < 0) return p.game;
  }
  return from[from.length - 1]?.game ?? null;
}
