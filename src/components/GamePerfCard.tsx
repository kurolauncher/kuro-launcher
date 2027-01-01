import { useEffect, useState, type ReactNode } from "react";
import { ShieldAlert } from "./icons";
import type { Game } from "../types";
import { api, type GameGpu, type GamePerf } from "../lib/tauri";
import { usePlatformInfo } from "../lib/platformInfo";
import { useI18n } from "../lib/i18n";
import { CorbelSwitch } from "./CorbelSwitch";

function Row({ title, text, children }: { title: string; text: string; children: ReactNode }) {
  return (
    <div className="border-t border-white/[0.06] pt-4 flex items-start justify-between gap-4">
      <div className="min-w-0">
        <div className="text-sm text-white/90">{title}</div>
        <p className="mt-0.5 text-xs text-white/45 leading-relaxed">{text}</p>
      </div>
      {children}
    </div>
  );
}

/** Performance settings of one game (Windows), on its page. */
export function GamePerfCard({ game }: { game: Game }) {
  const { pick } = useI18n();
  const platform = usePlatformInfo();
  const [perf, setPerf] = useState<GamePerf | null>(null);
  const [error, setError] = useState<string | null>(null);
  const windows = platform?.os === "windows";

  useEffect(() => {
    let alive = true;
    setPerf(null);
    setError(null);
    if (windows && (game.install_dir || game.exe_path)) {
      api.getGamePerf(game.id).then((p) => alive && setPerf(p)).catch(() => {});
    }
    return () => {
      alive = false;
    };
  }, [game.id, game.install_dir, game.exe_path, windows]);

  if (!perf) return null;
  const title = pick("Priorité haute pour ce jeu", "High priority for this game", "Prioridad alta para este juego", "Hohe Priorität für dieses Spiel", "Wysoki priorytet dla tej gry");
  const card = perf.gpu;
  const gpu = card?.chosen;
  const amd = card?.brand === "amd";
  const saveGpu = (next: GameGpu) => {
    setError(null);
    api.setGameGpu(game.id, next).then((saved) => setPerf({ ...perf, gpu: card && { ...card, chosen: saved } })).catch((e) => setError(String(e)));
  };
  // Just below the screen's rate: G-Sync stays on and the game doesn't queue frames.
  const suggested = perf.screen_hz ? perf.screen_hz - 3 : null;
  const limits = [...new Set([30, 60, 90, 120, suggested, gpu?.fps_limit ?? null].filter((v): v is number => v !== null))].sort((a, b) => a - b);
  const powerTitle = pick("Carte graphique à fond", "Graphics card at full speed", "Gráfica al máximo", "Grafikkarte auf Vollgas", "Karta graficzna na maksa");
  const oldDriver = pick("Mettez d'abord à jour votre pilote NVIDIA.", "Update your NVIDIA driver first.", "Actualiza antes tu controlador de NVIDIA.", "Aktualisiere zuerst deinen NVIDIA-Treiber.", "Najpierw zaktualizuj sterownik NVIDIA.");
  const dlssTitle = pick("Dernier DLSS", "Newest DLSS", "DLSS más reciente", "Neuestes DLSS", "Najnowszy DLSS");
  const dlssText = pick(
    "Remplace le DLSS du jeu par celui du pilote, le temps de la partie. Image souvent plus nette, parfois quelques images en moins. Le DLSS doit être activé dans le jeu.",
    "Replaces the game's DLSS with the driver's while you play. Often a sharper picture, sometimes a few frames less. DLSS must be on in the game.",
    "Sustituye el DLSS del juego por el del controlador durante la partida. Imagen a menudo más nítida, a veces algún fotograma menos. El DLSS debe estar activado en el juego.",
    "Ersetzt das DLSS des Spiels durch das des Treibers, solange du spielst. Oft schärfer, manchmal ein paar Bilder weniger. DLSS muss im Spiel aktiv sein.",
    "Zastępuje DLSS gry wersją ze sterownika na czas gry. Obraz często ostrzejszy, czasem kilka klatek mniej. DLSS musi być włączony w grze."
  );
  const framesTitle = pick("Images générées", "Generated frames", "Fotogramas generados", "Generierte Bilder", "Generowane klatki");
  const framesText = pick(
    "Le pilote ajoute des images entre celles du jeu : plus fluide, avec un peu de retard. Pour les jeux solo.",
    "The driver adds frames between the game's own: smoother, with a little more delay. For single-player games.",
    "El controlador añade fotogramas entre los del juego: más fluido, con algo más de retraso. Para juegos de un jugador.",
    "Der Treiber fügt Bilder zwischen denen des Spiels ein: flüssiger, mit etwas mehr Verzögerung. Für Einzelspieler.",
    "Sterownik dodaje klatki między klatkami gry: płynniej, z nieco większym opóźnieniem. Do gier dla jednego gracza."
  );
  const framesNvidia = pick(
    "NVIDIA garde ce réglage dans son appli : Graphismes → ce jeu → Smooth Motion.",
    "NVIDIA keeps this setting in its own app: Graphics → this game → Smooth Motion.",
    "NVIDIA reserva este ajuste a su app: Gráficos → este juego → Smooth Motion.",
    "NVIDIA behält diese Einstellung in der eigenen App: Grafik → dieses Spiel → Smooth Motion.",
    "NVIDIA trzyma to ustawienie w swojej aplikacji: Grafika → ta gra → Smooth Motion."
  );
  const framesInGame = pick(
    "Ce jeu a sa propre génération d'images, plus propre : activez-la dans ses réglages graphiques.",
    "This game has its own, cleaner frame generation: turn it on in its graphics settings.",
    "Este juego tiene su propia generación de fotogramas, más limpia: actívala en sus ajustes gráficos.",
    "Dieses Spiel hat eine eigene, sauberere Bildgenerierung: Aktiviere sie in den Grafikeinstellungen.",
    "Ta gra ma własne, lepsze generowanie klatek: włącz je w ustawieniach grafiki."
  );
  return (
    <div className="rounded-2xl bg-zinc-900 p-5 flex flex-col gap-4">
      <h2 className="text-sm font-semibold text-white">{pick("Performances", "Performance", "Rendimiento", "Leistung", "Wydajność")}</h2>
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0">
          <div className="text-sm text-white/90">{title}</div>
          <p className="mt-0.5 text-xs text-white/45 leading-relaxed">
            {perf.anti_cheat ? (
              <span className="inline-flex items-start gap-1.5">
                <ShieldAlert className="w-3.5 h-3.5 mt-0.5 shrink-0" />
                {pick(
                  `Impossible ici : ${perf.anti_cheat} surveille ce jeu.`,
                  `Not possible here: ${perf.anti_cheat} watches this game.`,
                  `No es posible aquí: ${perf.anti_cheat} vigila este juego.`,
                  `Hier nicht möglich: ${perf.anti_cheat} überwacht dieses Spiel.`,
                  `Tutaj niemożliwe: ${perf.anti_cheat} pilnuje tej gry.`
                )}
              </span>
            ) : (
              pick(
                "Le boost ralentit déjà les autres applis. À essayer seulement si le jeu saccade encore.",
                "The boost already slows down other apps. Only worth trying if the game still stutters.",
                "El boost ya frena las demás apps. Pruébalo solo si el juego sigue dando tirones.",
                "Der Boost bremst andere Apps bereits. Nur testen, wenn das Spiel noch ruckelt.",
                "Boost już spowalnia inne aplikacje. Wypróbuj tylko, jeśli gra nadal się zacina."
              )
            )}
          </p>
        </div>
        {!perf.anti_cheat && (
          <CorbelSwitch
            on={perf.adjust_game}
            label={title}
            onChange={(on) => {
              setError(null);
              api.setGameAdjust(game.id, on).then(() => setPerf({ ...perf, adjust_game: on })).catch((e) => setError(String(e)));
            }}
          />
        )}
      </div>
      {card?.limit && gpu && (
        <div className="border-t border-white/[0.06] pt-4">
          <div className="text-sm text-white/90">{pick("Limite d'images par seconde", "Frame rate limit", "Límite de fotogramas", "Bildraten-Limit", "Limit klatek")}</div>
          <p className="mt-0.5 text-xs text-white/45 leading-relaxed">
            {amd
              ? pick(
                  `Par le pilote AMD, le temps de la partie, pour les jeux en plein écran.${suggested ? ` ${suggested} convient à votre écran.` : ""}`,
                  `Through the AMD driver, while you play, for fullscreen games.${suggested ? ` ${suggested} suits your screen.` : ""}`,
                  `Con el controlador de AMD, durante la partida, en juegos a pantalla completa.${suggested ? ` ${suggested} va bien con tu pantalla.` : ""}`,
                  `Über den AMD-Treiber, solange du spielst, für Spiele im Vollbild.${suggested ? ` ${suggested} passt zu deinem Bildschirm.` : ""}`,
                  `Przez sterownik AMD, na czas gry, w grach pełnoekranowych.${suggested ? ` ${suggested} pasuje do twojego ekranu.` : ""}`
                )
              : suggested
              ? pick(
                  `Par le pilote NVIDIA, le temps de la partie. ${suggested} convient à votre écran : image régulière et moins de latence. Si le jeu a Reflex, activez-le dans ses réglages.`,
                  `Through the NVIDIA driver, while you play. ${suggested} suits your screen: steady picture, less latency. If the game has Reflex, turn it on in its settings.`,
                  `Con el controlador de NVIDIA, durante la partida. ${suggested} va bien con tu pantalla: imagen estable y menos latencia. Si el juego tiene Reflex, actívalo en sus ajustes.`,
                  `Über den NVIDIA-Treiber, solange du spielst. ${suggested} passt zu deinem Bildschirm: ruhiges Bild, weniger Latenz. Hat das Spiel Reflex, aktiviere es dort.`,
                  `Przez sterownik NVIDIA, na czas gry. ${suggested} pasuje do twojego ekranu: płynny obraz, mniejsze opóźnienie. Jeśli gra ma Reflex, włącz go w jej ustawieniach.`
                )
              : pick("Par le pilote NVIDIA, le temps de la partie.", "Through the NVIDIA driver, while you play.", "Con el controlador de NVIDIA, durante la partida.", "Über den NVIDIA-Treiber, solange du spielst.", "Przez sterownik NVIDIA, na czas gry.")}
          </p>
          <div className="mt-3 flex flex-wrap gap-1.5">
            {[null, ...limits].map((v) => (
              <button
                key={v ?? "off"}
                type="button"
                aria-pressed={gpu.fps_limit === v}
                onClick={() => saveGpu({ ...gpu, fps_limit: v })}
                className={`h-8 px-3 rounded-full text-xs font-semibold tabular-nums transition ${
                  gpu.fps_limit === v ? "bg-white text-zinc-950" : "bg-white/[0.06] text-white/60 hover:text-white"
                }`}
              >
                {v ?? pick("Aucune", "None", "Ninguno", "Keins", "Brak")}
              </button>
            ))}
          </div>
        </div>
      )}
      {gpu && card.max_power && (
        <div className="border-t border-white/[0.06] pt-4 flex items-start justify-between gap-4">
          <div className="min-w-0">
            <div className="text-sm text-white/90">{powerTitle}</div>
            <p className="mt-0.5 text-xs text-white/45 leading-relaxed">
              {pick(
                "Évite les baisses de fréquence dans les jeux légers. Consomme et chauffe plus.",
                "Avoids clock drops in light games. Uses more power and runs hotter.",
                "Evita bajadas de frecuencia en juegos ligeros. Consume y calienta más.",
                "Verhindert Taktabfälle in leichten Spielen. Mehr Verbrauch und Wärme.",
                "Zapobiega spadkom taktowania w lekkich grach. Większy pobór mocy i temperatura."
              )}
            </p>
          </div>
          <CorbelSwitch on={gpu.max_power} label={powerTitle} onChange={(on) => saveGpu({ ...gpu, max_power: on })} />
        </div>
      )}
      {gpu && card.newest_dlss && card.newest_dlss !== "anti_cheat" && (
        <Row title={dlssTitle} text={card.newest_dlss === "old_driver" ? oldDriver : dlssText}>
          {card.newest_dlss === "yes" && <CorbelSwitch on={gpu.newest_dlss} label={dlssTitle} onChange={(on) => saveGpu({ ...gpu, newest_dlss: on })} />}
        </Row>
      )}
      {gpu && card.made_frames && card.made_frames !== "anti_cheat" && (
        <Row title={framesTitle} text={card.made_frames === "old_driver" ? oldDriver : card.made_frames === "in_game" ? framesInGame : amd ? framesText : `${framesText} ${framesNvidia}`}>
          {card.made_frames === "yes" &&
            (amd ? (
              <CorbelSwitch on={gpu.made_frames} label={framesTitle} onChange={(on) => saveGpu({ ...gpu, made_frames: on })} />
            ) : (
              <button
                type="button"
                onClick={() => void api.openHealthPage("nvidia_app").catch((e) => setError(String(e)))}
                className="shrink-0 h-8 px-3.5 rounded-full bg-white/[0.08] hover:bg-white/[0.14] text-xs font-semibold text-white transition"
              >
                {pick("Ouvrir l'appli NVIDIA", "Open the NVIDIA app", "Abrir la app de NVIDIA", "NVIDIA App öffnen", "Otwórz aplikację NVIDIA")}
              </button>
            ))}
        </Row>
      )}
      {error && <p className="text-xs text-red-300">{error}</p>}
    </div>
  );
}
