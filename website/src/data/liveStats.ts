import { useEffect, useState } from "react";
import type { Messages } from "../i18n";
import buildData from "./build-data.json";

const ENDPOINT = "https://stats.kurolauncher.xyz/v1/public";
const REFRESH_MS = 60_000;
/** Below this, a "right now" figure says more about the hour than about Kuro. */
const MIN_LIVE = 10;

export type LiveStats = typeof buildData.stats;

/** Public counters: the build's snapshot first, then live, refreshed while the tab is visible. */
export function useLiveStats(): LiveStats {
  const [stats, setStats] = useState<LiveStats>(buildData.stats);

  useEffect(() => {
    let stopped = false;
    const refresh = async () => {
      if (document.hidden) return;
      try {
        const res = await fetch(ENDPOINT);
        if (!res.ok) return;
        const live = (await res.json()) as Record<string, unknown>;
        if (stopped) return;
        setStats((prev) => {
          const next = { ...prev };
          for (const key of Object.keys(next) as (keyof LiveStats)[]) {
            const value = live[key];
            if (typeof value === "number" && Number.isFinite(value)) next[key] = value;
          }
          return next;
        });
      } catch {
        // Offline or blocked: keep the last known numbers
      }
    };
    void refresh();
    const timer = window.setInterval(refresh, REFRESH_MS);
    document.addEventListener("visibilitychange", refresh);
    return () => {
      stopped = true;
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", refresh);
    };
  }, []);

  return stats;
}

/** The most immediate player count that is still meaningful. */
export function activePlayers(s: LiveStats, t: Messages["stats"]): { value: number; label: string; live: boolean } {
  if (s.playing_now >= MIN_LIVE) return { value: s.playing_now, label: t.playingNow, live: true };
  if (s.active_today >= MIN_LIVE) return { value: s.active_today, label: t.activeToday, live: true };
  return { value: s.active_week, label: t.activeWeek, live: false };
}
