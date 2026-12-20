import { create } from "zustand";
import type { SteamSocialData } from "../types";

/**
 * Data refreshed in the background (running games every few seconds, Steam
 * friends every minute, downloads every 15 s). Kept out of App so a refresh
 * only re-renders what shows it (see connectors.tsx), not the whole app.
 */

const sameJson = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

interface RunningState {
  ids: Set<string>;
  /** Ids of the games running now; the same games keep the same Set. */
  set: (ids: string[]) => void;
}

export const useRunningStore = create<RunningState>((set, get) => ({
  ids: new Set<string>(),
  set: (ids) => {
    const prev = get().ids;
    if (prev.size === ids.length && ids.every((id) => prev.has(id))) return;
    set({ ids: new Set(ids) });
  },
}));

interface SocialState {
  social: SteamSocialData | null;
  set: (next: SteamSocialData | null) => void;
}

export const useSocialStore = create<SocialState>((set, get) => ({
  social: null,
  set: (next) => {
    if (!sameJson(get().social, next)) set({ social: next });
  },
}));

interface DownloadsState {
  /** Downloads / installs / verifications in progress (nav badge). */
  active: number;
  set: (n: number) => void;
}

export const useDownloadsStore = create<DownloadsState>((set) => ({
  active: 0,
  set: (n) => set({ active: n }),
}));
