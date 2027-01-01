import { useEffect, useState } from "react";
import { Check } from "./icons";
import type { Game } from "../types";
import { api, type GameTip, type GameTips, type TipGoal } from "../lib/tauri";
import { tipMenu, tipValue, tipWords } from "../lib/gameTipWords";
import { usePlatformInfo } from "../lib/platformInfo";
import { useI18n } from "../lib/i18n";

const GOALS_KEY = "kuro.tipGoals";

/** What the player wants from each game: kept on this PC. */
export function readGoals(): Record<string, TipGoal> {
  try {
    return JSON.parse(localStorage.getItem(GOALS_KEY) ?? "{}") as Record<string, TipGoal>;
  } catch {
    return {};
  }
}

const saveGoal = (gameId: string, goal: TipGoal) => localStorage.setItem(GOALS_KEY, JSON.stringify({ ...readGoals(), [gameId]: goal }));

export const toChange = (tips: GameTips) => tips.tips.filter((t) => t.change).length;

/** The settings to use in one game, next to what it uses now. */
export function GameTipsList({ tips, onChange }: { tips: GameTips; onChange: (next: GameTips) => void }) {
  const { pick } = useI18n();
  const [showAll, setShowAll] = useState(false);
  const change = tips.tips.filter((t) => t.change);
  const unknown = tips.tips.filter((t) => !t.change && t.now === null);
  const fine = tips.tips.filter((t) => !t.change && t.now !== null);

  const setGoal = (goal: TipGoal) => {
    saveGoal(tips.game_id, goal);
    void api.getGameTips(tips.game_id, goal).then((next) => next && onChange(next)).catch(() => {});
  };

  const line = (t: GameTip) => {
    const { label, why } = tipWords(t.id, pick);
    return (
      <li key={t.id} className="py-3 flex items-start justify-between gap-4 border-t border-white/[0.06]">
        <div className="min-w-0">
          <div className="text-sm text-white/90">{label}</div>
          {why && (t.change || t.now === null) && <p className="mt-0.5 text-xs text-white/45 leading-relaxed">{why}</p>}
        </div>
        <div className="shrink-0 text-right text-sm tabular-nums">
          {t.change ? (
            <>
              <div className="font-semibold text-white">{tipValue(t.best, pick)}</div>
              <div className="text-xs text-white/45">
                {pick("Actuel", "Now", "Ahora", "Jetzt", "Teraz")} : {tipValue(t.now ?? "", pick)}
              </div>
            </>
          ) : t.now === null ? (
            <div className="font-semibold text-white">{tipValue(t.best, pick)}</div>
          ) : (
            <span className="inline-flex items-center gap-1.5 text-white/60">
              <Check className="w-3.5 h-3.5" />
              {tipValue(t.now, pick)}
            </span>
          )}
        </div>
      </li>
    );
  };

  const goals: [TipGoal, string][] = [
    ["fast", pick("Plus d'images", "More frames", "Más fotogramas", "Mehr Bilder", "Więcej klatek")],
    ["nice", pick("Plus beau", "Better looks", "Más bonito", "Schöner", "Ładniejszy obraz")],
  ];

  return (
    <div>
      <div className="pb-3 flex flex-wrap items-center justify-between gap-3">
        <p className="text-xs text-white/45">
          {tipMenu(tips.menu, pick)}
          {!tips.read && ` · ${pick("Kuro ne peut pas lire vos réglages actuels", "Kuro can't read your current settings", "Kuro no puede leer tus ajustes actuales", "Kuro kann deine aktuellen Einstellungen nicht lesen", "Kuro nie może odczytać obecnych ustawień")}`}
        </p>
        <div className="flex rounded-full bg-white/[0.06] p-0.5">
          {goals.map(([id, label]) => (
            <button
              key={id}
              type="button"
              aria-pressed={tips.goal === id}
              onClick={() => setGoal(id)}
              className={`h-7 px-3 rounded-full text-xs font-semibold transition ${tips.goal === id ? "bg-white text-zinc-950" : "text-white/60 hover:text-white"}`}
            >
              {label}
            </button>
          ))}
        </div>
      </div>
      {tips.read && change.length === 0 && (
        <p className="py-3 border-t border-white/[0.06] text-sm text-white/70">
          {pick("Rien à changer : ce jeu est bien réglé.", "Nothing to change: this game is well set up.", "Nada que cambiar: este juego está bien ajustado.", "Nichts zu ändern: Das Spiel ist gut eingestellt.", "Nic do zmiany: ta gra jest dobrze ustawiona.")}
        </p>
      )}
      <ul>{[...change, ...(tips.read ? [] : unknown)].map(line)}</ul>
      {tips.read && fine.length + unknown.length > 0 && (
        <>
          {showAll && <ul>{[...unknown, ...fine].map(line)}</ul>}
          <button type="button" aria-expanded={showAll} onClick={() => setShowAll((v) => !v)} className="mt-1 h-8 text-xs font-medium text-white/55 hover:text-white transition">
            {showAll
              ? pick("Masquer le reste", "Hide the rest", "Ocultar el resto", "Rest ausblenden", "Ukryj resztę")
              : pick(`Voir le reste (${fine.length + unknown.length})`, `Show the rest (${fine.length + unknown.length})`, `Ver el resto (${fine.length + unknown.length})`, `Rest zeigen (${fine.length + unknown.length})`, `Pokaż resztę (${fine.length + unknown.length})`)}
          </button>
        </>
      )}
    </div>
  );
}

/** On the page of a game (Windows). Nothing when Kuro has no advice for it. */
export function GameTipsCard({ game }: { game: Game }) {
  const { pick } = useI18n();
  const windows = usePlatformInfo()?.os === "windows";
  const [tips, setTips] = useState<GameTips | null>(null);

  useEffect(() => {
    let alive = true;
    setTips(null);
    if (!windows || !(game.install_dir || game.exe_path)) return;
    const load = () => void api.getGameTips(game.id, readGoals()[game.id] ?? null).then((t) => alive && setTips(t)).catch(() => {});
    load();
    // Back from the game: its settings may have changed.
    window.addEventListener("focus", load);
    return () => {
      alive = false;
      window.removeEventListener("focus", load);
    };
  }, [game.id, game.install_dir, game.exe_path, windows]);

  if (!tips) return null;
  return (
    <div className="rounded-2xl bg-zinc-900 p-5 flex flex-col gap-3">
      <h2 className="text-sm font-semibold text-white">{pick("Réglages conseillés", "Recommended settings", "Ajustes recomendados", "Empfohlene Einstellungen", "Zalecane ustawienia")}</h2>
      <GameTipsList tips={tips} onChange={setTips} />
    </div>
  );
}
