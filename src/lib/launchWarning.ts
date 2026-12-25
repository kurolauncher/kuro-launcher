import type { Game } from "../types";
import { PLATFORM_LABELS } from "./platforms";

/** Reported as refusing to start from another launcher, whatever the store. */
const REFUSES_OTHER_LAUNCHERS = ["marvel rivals"];

/** Online games that want their own launcher: fine from a store entry, not when only their program was added. */
const NEEDS_OWN_LAUNCHER = [
  ...REFUSES_OTHER_LAUNCHERS,
  "fortnite",
  "rocket league",
  "fall guys",
  "valorant",
  "league of legends",
  "2xko",
  "overwatch",
  "call of duty",
  "apex legends",
  "destiny 2",
  "rainbow six",
  "pubg",
  "battlefield",
  "grand theft auto v",
  "red dead redemption 2",
];

/** Folders a store installs into: a program added from there skips the store's sign-in. */
const STORE_FOLDERS: [RegExp, string][] = [
  [/[\\/]steamapps[\\/]common[\\/]/i, "Steam"],
  [/[\\/]epic games[\\/]/i, "Epic Games"],
  [/[\\/]riot games[\\/]/i, "Riot Client"],
];

/**
 * The launcher to use when `game` refuses to start from Kuro, or null when
 * nothing suggests that it would. An empty string: its launcher isn't known.
 */
export function mayRefuseKuro(game: Pick<Game, "name" | "source" | "exe_path">): string | null {
  const name = game.name.toLowerCase();
  const has = (list: string[]) => list.some((n) => name.includes(n));
  if (game.source !== "local") {
    return has(REFUSES_OTHER_LAUNCHERS) ? PLATFORM_LABELS[game.source] ?? "" : null;
  }
  const store = STORE_FOLDERS.find(([folder]) => folder.test(game.exe_path ?? ""));
  if (store) return store[1];
  return has(NEEDS_OWN_LAUNCHER) ? "" : null;
}
