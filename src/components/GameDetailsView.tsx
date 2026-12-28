import { useState } from "react";
import { motion } from "framer-motion";
import { ArrowLeft, Download, Gamepad2, Play, Square, Star } from "./icons";
import type { Game, GameCollection } from "../types";
import { formatLastPlayed, formatPlaytime, formatSize } from "../lib/tauri";
import { PLATFORM_LABELS } from "../lib/platforms";
import { OVERLAY_FADE } from "../lib/overlayMotion";
import { useI18n } from "../lib/i18n";
import { ESCAPE_LAYER, useEscape } from "../lib/escape";
import { gameHeroSrc, gameLogoSrc } from "./GameCover";
import { GameSheet, ImageEditorDialog, MoreMenu, useGameInfo } from "./GameSheet";
import { ProtonBadge } from "./ProtonBadge";
import { LaunchWarningBadge } from "./LaunchWarningBadge";
import { gameImageEditor } from "../plugins/builtin/covers";

interface GameDetailsViewProps {
  game: Game;
  running: boolean;
  launching: boolean;
  stopping: boolean;
  gameDailyMinutes?: Record<string, number>;
  hasCustomHero: boolean;
  /** Background of the game; an empty url restores the original. */
  onSetHero: (url: string) => Promise<void>;
  collections: GameCollection[];
  onChangeCollections: (next: GameCollection[]) => void;
  onPlay: (game: Game) => void;
  onStop: (game: Game) => void;
  onFocusGame: (game: Game) => void;
  onToggleFavorite: (game: Game) => void;
  onOpenFolder: (game: Game) => void;
  /** Shown on the home screen. */
  onHome: boolean;
  onToggleHome: (game: Game, visible: boolean) => void;
  onClose: () => void;
  /** Opens the image customizer right away (a game just added without art). */
  customizeOnOpen?: boolean;
}

/** Full page for one game: store details, requirements, installed version. */
export function GameDetailsView({
  game,
  running,
  launching,
  stopping,
  gameDailyMinutes,
  hasCustomHero,
  onSetHero,
  collections,
  onChangeCollections,
  onPlay,
  onStop,
  onFocusGame,
  onToggleFavorite,
  onOpenFolder,
  onHome,
  onToggleHome,
  onClose,
  customizeOnOpen = false,
}: GameDetailsViewProps) {
  const { pick } = useI18n();
  const info = useGameInfo(game, true);
  const [logoFailed, setLogoFailed] = useState(false);
  const [customizing, setCustomizing] = useState(customizeOnOpen);

  useEscape(ESCAPE_LAYER.gamePage, true, onClose);

  const logo = gameLogoSrc(game);
  const uninstalled = game.source === "steam" && !game.install_dir;
  return (
    <motion.section
      data-pad-scope
      variants={OVERLAY_FADE}
      initial="hidden"
      animate="shown"
      exit="leave"
      className="fixed inset-0 z-30 bg-zinc-950 overflow-y-auto"
    >
      {/* Header: the game's art, like the home screen */}
      <div className="relative min-h-[62vh] flex flex-col justify-end">
        <img
          src={gameHeroSrc(game)}
          alt=""
          onError={(e) => (e.currentTarget.style.display = "none")}
          className="absolute inset-0 w-full h-full object-cover"
        />
        <div className="absolute inset-0 bg-gradient-to-t from-zinc-950 via-zinc-950/60 to-zinc-950/10" />
        <div className="absolute inset-0 bg-gradient-to-r from-zinc-950/85 via-zinc-950/30 to-transparent" />

        <button
          type="button"
          onClick={onClose}
          className="absolute top-20 left-[4vw] h-9 pl-3 pr-4 rounded-full bg-black/55 hover:bg-black/75 inline-flex items-center gap-2 text-sm font-medium text-white transition"
        >
          <ArrowLeft className="w-4 h-4" />
          {pick("Retour", "Back", "Volver", "Zurück", "Wstecz")}
        </button>

        <div className="relative px-[4vw] pb-10 pt-32">
          {logo && !logoFailed ? (
            <img
              src={logo}
              alt={game.name}
              onError={() => setLogoFailed(true)}
              className="max-h-[16vh] max-w-[460px] object-contain object-left drop-shadow-[0_6px_20px_rgba(0,0,0,0.6)]"
            />
          ) : (
            <h1 className="text-[clamp(2.4rem,4.5vw,4.4rem)] font-extrabold leading-none tracking-tight text-white max-w-[60vw]">
              {game.name}
            </h1>
          )}
          <div className="mt-5 flex flex-wrap items-center gap-x-4 gap-y-2 text-[13px] text-white/70">
            <span className="font-semibold text-white">{PLATFORM_LABELS[game.source] ?? game.source}</span>
            {game.playtime_minutes > 0 && <span>{formatPlaytime(game.playtime_minutes)}</span>}
            {game.last_played > 0 && <span>{formatLastPlayed(game.last_played)}</span>}
            {game.size_on_disk > 0 && <span>{formatSize(game.size_on_disk)}</span>}
            <ProtonBadge game={game} />
            <LaunchWarningBadge game={game} />
          </div>
          <div className="mt-6 flex flex-wrap items-center gap-3">
            <button
              type="button"
              data-pad-default
              onClick={() => (running ? onFocusGame(game) : onPlay(game))}
              disabled={launching && !running}
              className="h-12 px-9 rounded-2xl bg-white text-zinc-950 inline-flex items-center gap-2.5 text-[15px] font-bold hover:bg-zinc-200 transition disabled:opacity-60"
            >
              {running ? (
                <Gamepad2 className="w-[18px] h-[18px]" />
              ) : uninstalled ? (
                <Download className="w-4 h-4" />
              ) : (
                <Play className="w-4 h-4 fill-current" />
              )}
              {running
                ? pick("Revenir au jeu", "Back to game", "Volver al juego", "Zurück zum Spiel", "Wróć do gry")
                : uninstalled
                  ? pick("Installer", "Install", "Instalar", "Installieren", "Zainstaluj")
                  : launching
                    ? pick("Lancement…", "Launching…", "Iniciando…", "Startet…", "Uruchamianie…")
                    : pick("Jouer", "Play", "Jugar", "Spielen", "Graj")}
            </button>
            {running && (
              <button
                type="button"
                onClick={() => onStop(game)}
                disabled={stopping}
                title={pick("Arrêter", "Stop", "Detener", "Beenden", "Zatrzymaj")}
                className="w-12 h-12 rounded-2xl bg-white/[0.12] hover:bg-white/20 flex items-center justify-center text-white transition"
              >
                <Square className="w-3.5 h-3.5 fill-current" />
              </button>
            )}
            <button
              type="button"
              onClick={() => onToggleFavorite(game)}
              title={pick("Favori", "Favorite", "Favorito", "Favorit", "Ulubione")}
              className="w-12 h-12 rounded-2xl bg-white/[0.12] hover:bg-white/20 flex items-center justify-center transition"
            >
              <Star className={`w-[18px] h-[18px] ${game.is_favorite ? "fill-white text-white" : "text-white/85"}`} />
            </button>
            <MoreMenu
              game={game}
              website={info.details?.website ?? null}
              collections={collections}
              onChangeCollections={onChangeCollections}
              onHome={onHome}
              onToggleHome={onToggleHome}
              onCustomize={gameImageEditor ? () => setCustomizing(true) : undefined}
              onOpenFolder={onOpenFolder}
              onResetHero={hasCustomHero ? () => void onSetHero("") : undefined}
            />
          </div>
        </div>
      </div>

      <div className="px-[4vw] pb-16">
        <GameSheet game={game} info={info} gameDailyMinutes={gameDailyMinutes} onSetHero={onSetHero} />
      </div>

      {customizing && <ImageEditorDialog game={game} onClose={() => setCustomizing(false)} />}
    </motion.section>
  );
}
