import { formatDate } from "../lib/intl";
import { useEffect, useState } from "react";
import { Lock, Trophy } from "./icons";
import type { Game, GameAchievementsSummary } from "../types";
import { api } from "../lib/tauri";
import { useI18n } from "../lib/i18n";

/** Steam achievements of one game (nothing for other stores). */
export function GameAchievements({ game }: { game: Game }) {
  const { pick, locale } = useI18n();
  const [achievements, setAchievements] = useState<GameAchievementsSummary | null>(null);
  const [achFilter, setAchFilter] = useState<"all" | "unlocked" | "locked">("all");
  const [showAllAch, setShowAllAch] = useState(false);

  useEffect(() => {
    let alive = true;
    setAchievements(null);
    setAchFilter("all");
    setShowAllAch(false);
    if (game.source !== "steam" || !game.appid) return;
    void api
      .getGameAchievements(game.appid)
      .then((a) => alive && setAchievements(a))
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [game.id, game.appid, game.source]);

  if (!achievements || achievements.total === 0) return null;
  const list = achievements.achievements.filter((a) => {
    if (achFilter === "unlocked") return a.unlocked;
    if (achFilter === "locked") return !a.unlocked;
    return true;
  });
  const visibleList = showAllAch ? list : list.slice(0, 8);

  return (
    <div className="rounded-2xl bg-white/[0.04] p-5 flex flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2.5">
          <Trophy className="w-4 h-4 text-amber-300" />
          <h3 className="text-sm font-semibold text-white">
            {pick("Succès Steam", "Steam Achievements", "Logros de Steam", "Steam-Erfolge")}
          </h3>
          <span className="px-2.5 py-0.5 rounded-full bg-white/[0.08] text-xs font-mono text-white/85 tabular-nums">
            {achievements.unlocked} / {achievements.total} · {achievements.percent}%
          </span>
        </div>

        <div className="inline-flex rounded-full bg-white/[0.06] p-0.5 gap-0.5">
          {(
            [
              ["all", pick("Tous", "All", "Todos", "Alle")],
              ["unlocked", pick("Débloqués", "Unlocked", "Desbloqueados", "Freigeschaltet")],
              ["locked", pick("Verrouillés", "Locked", "Bloqueados", "Gesperrt")],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              onClick={() => setAchFilter(id)}
              className={`px-3 h-7 rounded-full text-[11px] font-medium transition ${
                achFilter === id
                  ? "bg-accent text-zinc-950 font-semibold"
                  : "text-white/60 hover:text-white"
              }`}
            >
              {label}
            </button>
          ))}
        </div>
      </div>

      <div className="w-full h-1.5 rounded-full bg-white/10 overflow-hidden">
        <div
          className="h-full rounded-full bg-white transition-all duration-500"
          style={{ width: `${Math.min(100, achievements.percent)}%` }}
        />
      </div>

      {visibleList.length === 0 ? (
        <p className="text-xs text-white/45 py-2">
          {pick("Aucun succès dans cette catégorie.", "No achievements in this category.", "Sin logros en esta categoría.", "Keine Erfolge in dieser Kategorie.")}
        </p>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
          {visibleList.map((ach) => (
            <div
              key={ach.api_name || ach.name}
              className={`flex items-center gap-3 rounded-xl px-3 py-2.5 transition ${
                ach.unlocked ? "bg-white/[0.06]" : "bg-white/[0.025] opacity-70"
              }`}
            >
              <div className="relative w-10 h-10 rounded-lg overflow-hidden bg-zinc-900 shrink-0 flex items-center justify-center">
                {ach.icon_url ? (
                  <img
                    src={ach.icon_url}
                    alt={ach.name}
                    loading="lazy"
                    className={`w-full h-full object-cover ${
                      ach.unlocked ? "" : "grayscale opacity-65"
                    }`}
                  />
                ) : (
                  <Trophy className="w-4 h-4 text-white/35" />
                )}
                {!ach.unlocked && (
                  <span className="absolute bottom-0.5 right-0.5 w-4 h-4 rounded-full bg-black/75 flex items-center justify-center">
                    <Lock className="w-2.5 h-2.5 text-white/70" />
                  </span>
                )}
              </div>

              <div className="min-w-0 flex-1">
                <div className="flex items-center justify-between gap-2">
                  <span className="text-xs font-semibold text-white truncate">
                    {ach.name}
                  </span>
                  {ach.unlock_time && (
                    <span className="text-[10px] font-mono text-white/40 shrink-0">
                      {formatDate(new Date(ach.unlock_time * 1000), locale,
                        { day: "2-digit", month: "short", year: "2-digit" }
                      )}
                    </span>
                  )}
                </div>
                {ach.description && (
                  <p className="text-[11px] text-white/50 line-clamp-1 mt-0.5">
                    {ach.description}
                  </p>
                )}
              </div>
            </div>
          ))}
        </div>
      )}

      {list.length > 8 && (
        <div className="flex justify-center pt-1">
          <button
            type="button"
            onClick={() => setShowAllAch((v) => !v)}
            className="px-4 h-8 rounded-full bg-white/[0.07] hover:bg-white/[0.14] text-xs font-medium text-white/80 hover:text-white transition"
          >
            {showAllAch
              ? pick("Réduire", "Collapse", "Reducir", "Einklappen")
              : `${pick("Voir tout", "View all", "Ver todo", "Alle anzeigen")} (${list.length})`}
          </button>
        </div>
      )}
    </div>
  );
}
