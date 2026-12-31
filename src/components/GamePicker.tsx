import { useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { motion } from "framer-motion";
import { Dices, Play, X } from "./icons";
import type { Game } from "../types";
import { api, formatLastPlayed, formatMinutesShort } from "../lib/tauri";
import { draw, pickPool, usualMinutes } from "../lib/gamePick";
import { ESCAPE_LAYER, useEscape } from "../lib/escape";
import { useI18n } from "../lib/i18n";
import { GameCover } from "./GameCover";

/** "What do we play?": a game drawn at random, that fits the free time. */
export function GamePicker({
  games,
  onPlay,
  onOpenDetails,
  onClose,
}: {
  games: Game[];
  onPlay: (game: Game) => void;
  onOpenDetails: (game: Game) => void;
  onClose: () => void;
}) {
  const { pick } = useI18n();
  const [minutes, setMinutes] = useState<number | null>(null);
  const [usual, setUsual] = useState<Map<string, number> | null>(null);
  const [game, setGame] = useState<Game | null>(null);
  const shown = useRef<string | null>(null);
  useEscape(ESCAPE_LAYER.dialog, true, onClose);

  useEffect(() => {
    let alive = true;
    api
      .getPlaytimeAnalytics()
      .then((a) => usualMinutes(a.game_daily_minutes))
      .catch(() => new Map<string, number>())
      .then((m) => alive && setUsual(m));
    return () => {
      alive = false;
    };
  }, []);

  const pool = useMemo(
    () => (usual ? pickPool(games, usual, minutes, Date.now() / 1000) : []),
    [games, usual, minutes]
  );
  const roll = () => {
    const next = draw(pool, shown.current, Math.random());
    shown.current = next?.id ?? null;
    setGame(next);
  };
  const latest = useRef(roll);
  latest.current = roll;
  // A first game right away, and another one when the time changes.
  useEffect(() => {
    if (usual) latest.current();
  }, [usual, minutes]);

  const times: [number | null, string][] = [
    [30, "30 min"],
    [60, "1 h"],
    [120, "2 h"],
    [null, pick("Peu importe", "Any", "Da igual", "Egal", "Dowolnie")],
  ];
  const typical = game && usual?.get(game.id);

  return createPortal(
    <motion.div
      data-pad-scope
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      transition={{ duration: 0.15 }}
      onClick={onClose}
      className="fixed inset-0 z-[100] bg-black/75 flex items-center justify-center p-8 text-white select-none"
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label={pick("On joue à quoi ?", "What do we play?", "¿A qué jugamos?", "Was spielen wir?", "W co gramy?")}
        onClick={(e) => e.stopPropagation()}
        className="w-full max-w-xl max-h-full overflow-y-auto rounded-3xl bg-zinc-900 p-6 shadow-[0_32px_80px_rgba(0,0,0,0.8)]"
      >
        <div className="flex items-center justify-between gap-4">
          <h2 className="text-xl font-bold">
            {pick("On joue à quoi ?", "What do we play?", "¿A qué jugamos?", "Was spielen wir?", "W co gramy?")}
          </h2>
          <button
            type="button"
            onClick={onClose}
            aria-label={pick("Fermer", "Close", "Cerrar", "Schließen", "Zamknij")}
            className="w-9 h-9 rounded-xl flex items-center justify-center text-white/60 hover:text-white hover:bg-white/[0.08]"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="mt-4 text-xs text-white/55">
          {pick("Tu as combien de temps ?", "How much time do you have?", "¿Cuánto tiempo tienes?", "Wie viel Zeit hast du?", "Ile masz czasu?")}
        </div>
        <div className="mt-2 flex flex-wrap gap-2">
          {times.map(([value, label]) => (
            <button
              key={label}
              type="button"
              aria-pressed={minutes === value}
              onClick={() => setMinutes(value)}
              className={`h-9 px-4 rounded-xl text-sm font-semibold transition-colors ${
                minutes === value ? "bg-white text-zinc-950" : "bg-white/[0.07] text-white/75 hover:bg-white/[0.13]"
              }`}
            >
              {label}
            </button>
          ))}
        </div>

        <div className="mt-6 min-h-[210px] flex items-center gap-6">
          {game ? (
            <>
              <motion.div
                key={game.id}
                initial={{ opacity: 0, scale: 0.94 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.22, ease: [0.22, 1, 0.36, 1] }}
                className="relative w-[140px] aspect-[2/3] shrink-0 rounded-2xl overflow-hidden bg-white/[0.06]"
              >
                <GameCover game={game} />
              </motion.div>
              <div className="min-w-0 flex-1">
                <div className="text-2xl font-bold leading-tight line-clamp-3">{game.name}</div>
                <div className="mt-2 text-sm text-white/60">{formatLastPlayed(game.last_played)}</div>
                {typical ? (
                  <div className="mt-1 text-sm text-white/60">
                    {pick("D'habitude", "Usually", "Normalmente", "Meistens", "Zwykle")} {formatMinutesShort(typical)}{" "}
                    {pick("par jour de jeu", "per day played", "por día de juego", "pro Spieltag", "na dzień gry")}
                  </div>
                ) : null}
              </div>
            </>
          ) : usual ? (
            <p className="text-sm text-white/60">
              {pick(
                "Aucun jeu installé ne tient dans ce temps. Essaie une durée plus longue.",
                "No installed game fits in that time. Try a longer one.",
                "Ningún juego instalado cabe en ese tiempo. Prueba con más.",
                "Kein installiertes Spiel passt in diese Zeit. Versuch es länger.",
                "Żadna zainstalowana gra nie mieści się w tym czasie. Wybierz dłuższy."
              )}
            </p>
          ) : null}
        </div>

        <div className="mt-6 flex flex-wrap gap-2">
          <button
            type="button"
            data-pad-default
            disabled={!game}
            onClick={() => {
              if (!game) return;
              onClose();
              onPlay(game);
            }}
            className="h-11 px-6 rounded-xl bg-white text-zinc-950 text-sm font-bold inline-flex items-center gap-2 hover:bg-zinc-200 disabled:opacity-40"
          >
            <Play className="w-4 h-4" />
            {pick("Jouer", "Play", "Jugar", "Spielen", "Graj")}
          </button>
          <button
            type="button"
            disabled={pool.length < 2}
            onClick={roll}
            className="h-11 px-5 rounded-xl bg-white/[0.08] text-sm font-semibold inline-flex items-center gap-2 hover:bg-white/[0.14] disabled:opacity-40"
          >
            <Dices className="w-[18px] h-[18px]" />
            {pick("Un autre", "Another one", "Otro", "Ein anderes", "Inna")}
          </button>
          <button
            type="button"
            disabled={!game}
            onClick={() => {
              if (!game) return;
              onClose();
              onOpenDetails(game);
            }}
            className="h-11 px-5 rounded-xl text-sm font-semibold text-white/65 hover:text-white hover:bg-white/[0.08] disabled:opacity-40"
          >
            {pick("Voir la fiche", "See its page", "Ver su ficha", "Zur Spielseite", "Zobacz stronę")}
          </button>
        </div>
      </div>
    </motion.div>,
    document.body
  );
}
