import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import type { Game, LaunchStage } from "../types";
import { api, resolveImageSrc } from "../lib/tauri";
import { useI18n } from "../lib/i18n";
import { ESCAPE_LAYER, useEscape } from "../lib/escape";
import { LiquidLogo } from "./KuroLoader";

interface LaunchScreenProps {
  game: Game;
  stage: LaunchStage;
  reducedMotion?: boolean;
}

/** From PLAY until the game is there: Kuro in front, the stores behind it (launch_stage.rs). */
export function LaunchScreen({ game, stage, reducedMotion = false }: LaunchScreenProps) {
  const { pick } = useI18n();
  const [heroFailed, setHeroFailed] = useState(false);
  const [logoFailed, setLogoFailed] = useState(false);
  const { phase, launcher } = stage;
  const hero = resolveImageSrc(heroFailed ? game.cover_url : game.hero_url || game.cover_url);
  const logo = resolveImageSrc(game.logo_url);
  const waiting = phase === "waiting" || phase === "client";

  useEffect(() => {
    // Enter must not press PLAY again behind this screen.
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
  }, []);
  useEscape(ESCAPE_LAYER.launch, true, () => void api.leaveLaunchScreen(false));

  const message = !waiting
    ? pick("C'est parti !", "Here we go!", "¡Vamos allá!", "Los geht's!", "Zaczynamy!")
    : phase === "client" && launcher
      ? pick(
          `Continue dans ${launcher}`,
          `Continue in ${launcher}`,
          `Continúa en ${launcher}`,
          `Mach in ${launcher} weiter`,
          `Kontynuuj w ${launcher}`
        )
      : launcher
        ? pick(
            `${launcher} prépare le jeu…`,
            `${launcher} is getting the game ready…`,
            `${launcher} está preparando el juego…`,
            `${launcher} bereitet das Spiel vor…`,
            `${launcher} przygotowuje grę…`
          )
        : pick("Le jeu se lance…", "The game is starting…", "El juego se está iniciando…", "Das Spiel startet…", "Gra się uruchamia…");

  return (
    <motion.div
      role="status"
      aria-label={`${game.name} — ${message}`}
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0 }}
      transition={{ duration: 0.25, ease: [0.22, 1, 0.36, 1] }}
      className="fixed inset-0 z-[115] bg-zinc-950 text-white select-none overflow-hidden"
    >
      {hero && (
        <motion.img
          src={hero}
          alt=""
          onError={() => setHeroFailed(true)}
          initial={{ scale: 1 }}
          animate={{ scale: reducedMotion ? 1 : 1.08 }}
          transition={{ duration: 40, ease: "linear" }}
          className="absolute inset-0 w-full h-full object-cover opacity-35"
        />
      )}
      <div className="absolute inset-0 bg-gradient-to-t from-zinc-950 via-zinc-950/40 to-zinc-950/60" />

      <div className="absolute inset-0 flex flex-col items-center justify-center gap-10 px-[6vw]">
        {logo && !logoFailed ? (
          <img
            src={logo}
            alt={game.name}
            onError={() => setLogoFailed(true)}
            className="max-h-[22vh] max-w-[min(520px,60vw)] object-contain"
          />
        ) : (
          <h1 className="text-center text-[clamp(2.4rem,5vw,4.5rem)] font-extrabold tracking-tight leading-tight">{game.name}</h1>
        )}
        <LiquidLogo done={!waiting} reducedMotion={reducedMotion} pace={12000} className="w-24 h-24" />
        <span className="text-base font-medium text-white/70">{message}</span>
      </div>

      {waiting && (
        <div className="absolute inset-x-0 bottom-[7vh] flex items-center justify-center gap-3">
          {launcher && (
            <button
              type="button"
              onClick={() => void api.leaveLaunchScreen(true)}
              className="px-5 h-11 rounded-full bg-white text-zinc-950 text-sm font-semibold hover:bg-white/90 transition-colors"
            >
              {pick(`Voir ${launcher}`, `Show ${launcher}`, `Ver ${launcher}`, `${launcher} anzeigen`, `Pokaż ${launcher}`)}
            </button>
          )}
          <button
            type="button"
            onClick={() => void api.leaveLaunchScreen(false)}
            className="px-5 h-11 rounded-full bg-zinc-800 text-white text-sm font-semibold hover:bg-zinc-700 transition-colors"
          >
            {pick("Masquer", "Hide", "Ocultar", "Ausblenden", "Ukryj")}
          </button>
        </div>
      )}
    </motion.div>
  );
}
