import { useEffect, useState } from "react";
import { Check, Loader2, RotateCcw } from "./icons";
import type { Game } from "../types";
import { api, type GameTip, type GameTips, type TipGoal } from "../lib/tauri";
import { tipMenu, tipValue, tipWords } from "../lib/gameTipWords";
import { usePlatformInfo } from "../lib/platformInfo";
import { useI18n } from "../lib/i18n";
import { askConfirm } from "./ConfirmDialog";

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
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const change = tips.tips.filter((t) => t.change);
  const unknown = tips.tips.filter((t) => !t.change && t.now === null);
  const fine = tips.tips.filter((t) => !t.change && t.now !== null);

  const setGoal = (goal: TipGoal) => {
    saveGoal(tips.game_id, goal);
    void api.getGameTips(tips.game_id, goal).then((next) => next && onChange(next)).catch(() => {});
  };

  const forKuro = change.filter((t) => t.write);
  const byHand = change.length - forKuro.length;

  const write = async (ask: Parameters<typeof askConfirm>[0], run: () => Promise<GameTips | null>) => {
    if (!(await askConfirm(ask))) return;
    setBusy(true);
    setError(null);
    try {
      const next = await run();
      if (next) onChange(next);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const apply = () => {
    const list = forKuro.map((t) => `${tipWords(t.id, pick).label} : ${tipValue(t.now ?? "", pick)} → ${tipValue(t.best, pick)}`).join("\n");
    void write(
      {
        title: pick(`Régler ${tips.name} ?`, `Set up ${tips.name}?`, `¿Ajustar ${tips.name}?`, `${tips.name} einstellen?`, `Ustawić ${tips.name}?`),
        text: `${list}\n\n${pick(
          "Kuro change ces lignes dans les réglages du jeu et garde les anciennes valeurs pour pouvoir annuler.",
          "Kuro changes these lines in the game's settings and keeps the old values so you can undo.",
          "Kuro cambia estas líneas en los ajustes del juego y guarda los valores anteriores para poder deshacer.",
          "Kuro ändert diese Zeilen in den Spieleinstellungen und merkt sich die alten Werte zum Rückgängigmachen.",
          "Kuro zmieni te wiersze w ustawieniach gry i zachowa stare wartości, aby można było cofnąć."
        )}`,
        action: pick("Appliquer", "Apply", "Aplicar", "Anwenden", "Zastosuj"),
      },
      () => api.applyGameTips(tips.game_id, tips.goal, forKuro.map((t) => t.id))
    );
  };

  const undo = () =>
    void write(
      {
        title: pick("Remettre vos réglages ?", "Put your settings back?", "¿Restaurar tus ajustes?", "Deine Einstellungen wiederherstellen?", "Przywrócić twoje ustawienia?"),
        text: pick(
          "Les valeurs d'avant Kuro reviennent. Ce que vous avez changé vous-même depuis est gardé.",
          "The values from before Kuro come back. What you changed yourself since then is kept.",
          "Vuelven los valores de antes de Kuro. Se conserva lo que hayas cambiado tú después.",
          "Die Werte von vor Kuro kommen zurück. Was du seitdem selbst geändert hast, bleibt.",
          "Wrócą wartości sprzed zmian Kuro. To, co potem zmieniono ręcznie, zostanie."
        ),
        action: pick("Remettre", "Put back", "Restaurar", "Wiederherstellen", "Przywróć"),
      },
      () => api.undoGameTips(tips.game_id, tips.goal)
    );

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
      {(forKuro.length > 0 || tips.applied) && (
        <div className="py-3 border-t border-white/[0.06] flex flex-wrap items-center gap-2">
          {forKuro.length > 0 && (
            <button type="button" disabled={busy} onClick={apply} className="inline-flex items-center gap-1.5 h-9 px-4 rounded-full bg-white text-zinc-950 text-xs font-semibold hover:bg-zinc-200 transition disabled:opacity-50">
              {busy && <Loader2 className="w-3.5 h-3.5 animate-spin" />}
              {pick(`Appliquer pour moi (${forKuro.length})`, `Apply for me (${forKuro.length})`, `Aplicar por mí (${forKuro.length})`, `Für mich anwenden (${forKuro.length})`, `Zastosuj za mnie (${forKuro.length})`)}
            </button>
          )}
          {tips.applied && (
            <button type="button" disabled={busy} onClick={undo} className={`inline-flex items-center gap-1.5 h-9 px-4 rounded-full text-xs font-medium text-white/70 hover:text-white hover:bg-white/[0.08] transition disabled:opacity-50 ${forKuro.length === 0 ? "-ml-4" : ""}`}>
              <RotateCcw className="w-3.5 h-3.5" />
              {pick("Remettre comme avant", "Put back as before", "Dejar como antes", "Wie vorher", "Przywróć poprzednie")}
            </button>
          )}
          {forKuro.length > 0 && byHand > 0 && (
            <span className="text-xs text-white/45">
              {pick(`${byHand} à changer vous-même dans le jeu`, `${byHand} to change yourself in the game`, `${byHand} por cambiar en el juego`, `${byHand} selbst im Spiel ändern`, `Do zmiany w grze: ${byHand}`)}
            </span>
          )}
        </div>
      )}
      {error && <p className="pb-2 text-xs text-red-300">{error}</p>}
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
