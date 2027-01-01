import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import {
  ExternalLink,
  Eye,
  EyeOff,
  FolderOpen,
  FolderPlus,
  Image as ImageIcon,
  ImagePlus,
  MoreHorizontal,
  RotateCcw,
  X,
  type Icon,
} from "./icons";
import type { Game, GameCollection, GameDetails } from "../types";
import { api, formatMinutesShort, formatPlaytime, formatSize, resolveImageSrc, type GameInstallInfo } from "../lib/tauri";
import { sumDaysInWindow } from "../lib/playtime";
import { useI18n } from "../lib/i18n";
import { ESCAPE_LAYER, useEscape } from "../lib/escape";
import { CollectionList } from "./CollectionMenu";
import { GameAchievements } from "./GameAchievements";
import { TimeToBeatRow } from "./TimeToBeatRow";
import { DlssPanel } from "./DlssPanel";
import { GamePerfCard } from "./GamePerfCard";
import { GameTipsCard } from "./GameTipsList";
import { gameImageEditor } from "../plugins/builtin/covers";

/* What is known about one game, shared by its own page (GameDetailsView) and
   the classic home, where it is below the fold (ClassicHome). */

export interface GameInfo {
  details: GameDetails | null;
  install: GameInstallInfo | null;
  loading: boolean;
}

/** Store page and installed version; nothing is asked until `enabled`. */
export function useGameInfo(game: Game, enabled: boolean): GameInfo {
  const [details, setDetails] = useState<GameDetails | null>(null);
  const [install, setInstall] = useState<GameInstallInfo | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!enabled) return;
    let alive = true;
    setLoading(true);
    setDetails(null);
    setInstall(null);
    const appid = game.appid ?? game.id;
    void Promise.allSettled([api.getGameDetails(appid), api.getGameInstallInfo(game.id)]).then(([d, i]) => {
      if (!alive) return;
      if (d.status === "fulfilled") setDetails(d.value ?? null);
      if (i.status === "fulfilled") setInstall(i.value);
      setLoading(false);
    });
    return () => {
      alive = false;
    };
  }, [game.id, game.appid, enabled]);

  return { details, install, loading };
}

/** Description, screenshots, achievements, requirements and the facts card. */
export function GameSheet({
  game,
  info: { details, install, loading },
  gameDailyMinutes,
  onSetHero,
}: {
  game: Game;
  info: GameInfo;
  gameDailyMinutes?: Record<string, number>;
  /** Uses a screenshot as the game's background. */
  onSetHero: (url: string) => Promise<void>;
}) {
  const { pick, lang } = useI18n();
  const [reqTab, setReqTab] = useState<"min" | "rec">("min");
  const [aboutOpen, setAboutOpen] = useState(false);
  const [shot, setShot] = useState<string | null>(null);
  useEscape(ESCAPE_LAYER.dialog, shot !== null, () => setShot(null));

  // Epic sends ISO dates; Steam already sends text in the right language.
  const releaseDate = (raw?: string) => {
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(raw?.trim() ?? "");
    return m ? dateFmt(new Date(+m[1], +m[2] - 1, +m[3]).getTime() / 1000) : raw;
  };
  const last14Days = Math.max(game.playtime_2weeks_minutes || 0, sumDaysInWindow(gameDailyMinutes, 14));
  const reqs = reqTab === "min" ? details?.requirements_min : details?.requirements_rec || details?.requirements_min;
  const hasReqs = Boolean(details?.requirements_min || details?.requirements_rec);
  const dateFmt = (unix: number) =>
    new Date(unix * 1000).toLocaleDateString(lang === "en" ? "en-US" : lang, { day: "numeric", month: "long", year: "numeric" });

  const row = (label: string, value: string | null | undefined) =>
    value ? (
      <div className="flex items-start justify-between gap-4 py-2.5 border-t border-white/[0.06] first:border-t-0">
        <span className="text-xs text-white/45 shrink-0">{label}</span>
        <span className="text-sm text-white/85 text-right break-words min-w-0">{value}</span>
      </div>
    ) : null;

  return (
    <>
      <div className="grid gap-8 lg:grid-cols-[minmax(0,1fr)_360px]">
        <div className="min-w-0 flex flex-col gap-8">
          {loading && <p className="text-sm text-white/40">{pick("Chargement…", "Loading…", "Cargando…", "Wird geladen…", "Wczytywanie…")}</p>}

          {details?.short_description && (
            <section>
              <h2 className="text-lg font-semibold text-white mb-2">{pick("À propos", "About", "Acerca de", "Über das Spiel", "O grze")}</h2>
              <p className="text-[15px] text-white/75 leading-relaxed">{details.short_description}</p>
              {details.about && (
                <>
                  <div
                    className={`mt-3 text-sm text-white/55 leading-relaxed whitespace-pre-line overflow-hidden ${
                      aboutOpen ? "" : "max-h-40 [mask-image:linear-gradient(to_bottom,black_60%,transparent)]"
                    }`}
                  >
                    {details.about}
                  </div>
                  <button
                    type="button"
                    onClick={() => setAboutOpen((o) => !o)}
                    className="mt-2 text-xs font-semibold text-white/60 hover:text-white"
                  >
                    {aboutOpen
                      ? pick("Réduire", "Show less", "Mostrar menos", "Weniger", "Mniej")
                      : pick("Lire la suite", "Read more", "Leer más", "Mehr lesen", "Czytaj dalej")}
                  </button>
                </>
              )}
            </section>
          )}

          {details && details.screenshots.length > 0 && (
            <section>
              <h2 className="text-lg font-semibold text-white mb-3">{pick("Captures", "Screenshots", "Capturas", "Screenshots", "Zrzuty")}</h2>
              <div className="flex gap-3 overflow-x-auto no-scrollbar -mx-1 px-1 py-1">
                {details.screenshots.map((src) => (
                  <button
                    key={src}
                    type="button"
                    onClick={() => setShot(src)}
                    className="shrink-0 w-72 aspect-video rounded-xl overflow-hidden bg-zinc-900 hover:scale-[1.02] transition-transform"
                  >
                    <img src={src} alt="" loading="lazy" className="w-full h-full object-cover" />
                  </button>
                ))}
              </div>
            </section>
          )}

          <GameAchievements game={game} />

          {hasReqs && (
            <section>
              <div className="flex items-center justify-between gap-3 mb-3">
                <h2 className="text-lg font-semibold text-white">
                  {pick("Configuration requise", "System requirements", "Requisitos del sistema", "Systemanforderungen", "Wymagania systemowe")}
                </h2>
                {details?.requirements_rec && (
                  <div className="inline-flex rounded-full bg-zinc-900 p-0.5 gap-0.5">
                    {(["min", "rec"] as const).map((t) => (
                      <button
                        key={t}
                        type="button"
                        onClick={() => setReqTab(t)}
                        className={`px-3 h-7 rounded-full text-xs font-semibold transition ${
                          reqTab === t ? "bg-accent text-zinc-950" : "text-white/60 hover:text-white"
                        }`}
                      >
                        {t === "min"
                          ? pick("Minimum", "Minimum", "Mínimos", "Minimum", "Minimalne")
                          : pick("Recommandée", "Recommended", "Recomendados", "Empfohlen", "Zalecane")}
                      </button>
                    ))}
                  </div>
                )}
              </div>
              <div className="rounded-2xl bg-zinc-900 p-5 text-sm text-white/70 leading-relaxed whitespace-pre-line">{reqs}</div>
            </section>
          )}

          {!loading && !details && (
            <p className="text-sm text-white/40">
              {pick(
                "Pas de fiche détaillée pour ce jeu (il n'est pas sur la boutique Steam).",
                "No detailed sheet for this game (it isn't on the Steam store).",
                "No hay ficha detallada para este juego (no está en la tienda de Steam).",
                "Keine Details für dieses Spiel (nicht im Steam-Shop).",
                "Brak szczegółów dla tej gry (nie ma jej w sklepie Steam)."
              )}
            </p>
          )}
        </div>

        {/* Side card */}
        <aside className="flex flex-col gap-5">
          <div className="rounded-2xl bg-zinc-900 px-5 py-3">
            {row(pick("Temps de jeu", "Playtime", "Tiempo de juego", "Spielzeit", "Czas gry"), game.playtime_minutes > 0 ? formatPlaytime(game.playtime_minutes) : null)}
            {row(pick("14 derniers jours", "Last 14 days", "Últimos 14 días", "Letzte 14 Tage", "Ostatnie 14 dni"), last14Days > 0 ? formatMinutesShort(last14Days) : null)}
            {row(pick("Développeur", "Developer", "Desarrollador", "Entwickler", "Producent"), details?.developers.join(", "))}
            {row(pick("Éditeur", "Publisher", "Editor", "Publisher", "Wydawca"), details?.publishers.join(", "))}
            {row(pick("Sortie", "Release date", "Lanzamiento", "Erschienen", "Premiera"), releaseDate(details?.release_date))}
            {row(pick("Genres", "Genres", "Géneros", "Genres", "Gatunki"), details?.genres.join(", "))}
            {row("Metacritic", details?.metacritic_score ? String(details.metacritic_score) : null)}
            <TimeToBeatRow game={game} />
            {row(pick("Version installée", "Installed version", "Versión instalada", "Installierte Version", "Zainstalowana wersja"), install?.build_id ? `Build ${install.build_id}` : null)}
            {row(pick("Dernière mise à jour", "Last updated", "Última actualización", "Zuletzt aktualisiert", "Ostatnia aktualizacja"), install?.last_updated ? dateFmt(install.last_updated) : null)}
            {row(pick("Taille", "Size", "Tamaño", "Größe", "Rozmiar"), (install?.size_on_disk ?? game.size_on_disk) > 0 ? formatSize(install?.size_on_disk ?? game.size_on_disk) : null)}
            {row(pick("Emplacement", "Location", "Ubicación", "Speicherort", "Lokalizacja"), install?.install_dir ?? game.install_dir)}
          </div>

          <GameTipsCard game={game} />
          <GamePerfCard game={game} />
          <DlssPanel game={game} storeAntiCheat={(details?.categories ?? []).some((c) => /anti-?cheat/i.test(c))} />

          {details?.categories && details.categories.length > 0 && (
            <div className="flex flex-wrap gap-1.5">
              {details.categories.map((c) => (
                <span key={c} className="px-3 h-7 inline-flex items-center rounded-full bg-zinc-900 text-xs text-white/65">
                  {c}
                </span>
              ))}
            </div>
          )}
        </aside>
      </div>

      {/* Screenshot viewer */}
      {shot && createPortal(
        <div data-pad-scope onClick={() => setShot(null)} className="fixed inset-0 z-[70] bg-black/90 flex flex-col items-center justify-center gap-5 p-10">
          <img src={resolveImageSrc(shot)} alt="" className="min-h-0 max-w-full rounded-2xl" onClick={(e) => e.stopPropagation()} />
          <div className="flex gap-2" onClick={(e) => e.stopPropagation()}>
            <button
              type="button"
              onClick={() => {
                void onSetHero(shot);
                setShot(null);
              }}
              className="h-10 px-5 rounded-xl bg-white text-zinc-950 hover:bg-zinc-200 inline-flex items-center gap-2 text-sm font-bold transition"
            >
              <ImageIcon className="w-4 h-4" />
              {pick("Mettre en fond", "Use as background", "Usar como fondo", "Als Hintergrund", "Ustaw jako tło")}
            </button>
            <button type="button" onClick={() => setShot(null)} className="h-10 px-5 rounded-xl bg-white/10 hover:bg-white/20 text-sm font-semibold text-white transition">
              {pick("Fermer", "Close", "Cerrar", "Schließen", "Zamknij")}
            </button>
          </div>
        </div>,
        document.body
      )}
    </>
  );
}

/** Covers, background and logo from SteamGridDB, a link or a file.
 *  On <body>: inside a page it would sit under the top bar. */
export function ImageEditorDialog({ game, onClose }: { game: Game; onClose: () => void }) {
  const { pick } = useI18n();
  useEscape(ESCAPE_LAYER.dialog, true, onClose);
  if (!gameImageEditor) return null;
  return createPortal(
        <div data-pad-scope className="fixed inset-0 z-[70] bg-black/80 flex items-start justify-center overflow-y-auto p-8" onClick={() => onClose()}>
          <div className="relative w-full max-w-5xl rounded-3xl bg-zinc-950 p-7 shadow-2xl" onClick={(e) => e.stopPropagation()}>
            <button
              type="button"
              onClick={() => onClose()}
              aria-label={pick("Fermer", "Close", "Cerrar", "Schließen", "Zamknij")}
              className="absolute top-4 right-4 w-9 h-9 rounded-full bg-white/[0.08] hover:bg-white/[0.16] flex items-center justify-center text-white/80 transition"
            >
              <X className="w-4 h-4" />
            </button>
            {(() => {
              const Editor = gameImageEditor;
              return <Editor game={game} />;
            })()}
          </div>
        </div>,
        document.body
      );
}

/** Everything about a game that isn't "play it": one "…" button. */
export function MoreMenu({
  game,
  website,
  collections,
  onChangeCollections,
  onHome,
  onToggleHome,
  onCustomize,
  onOpenFolder,
  onResetHero,
  round = false,
}: {
  game: Game;
  website: string | null;
  collections: GameCollection[];
  onChangeCollections: (next: GameCollection[]) => void;
  onHome: boolean;
  onToggleHome: (game: Game, visible: boolean) => void;
  onCustomize?: () => void;
  onOpenFolder: (game: Game) => void;
  onResetHero?: () => void;
  /** A circle, to match the buttons of the home screen. */
  round?: boolean;
}) {
  const { pick } = useI18n();
  const [open, setOpen] = useState<false | "main" | "collections">(false);
  const ref = useRef<HTMLDivElement>(null);
  useEscape(ESCAPE_LAYER.popover, open !== false, () => setOpen(open === "collections" ? "main" : false));
  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) setOpen(false);
    };
    window.addEventListener("mousedown", onDown);
    return () => window.removeEventListener("mousedown", onDown);
  }, [open]);

  const inCollections = collections.filter((c) => c.game_ids.includes(game.id)).length;
  const row = (RowIcon: Icon, label: string, run: () => void, value?: string) => (
    <button
      type="button"
      onClick={run}
      className="w-full h-10 px-3 rounded-xl flex items-center gap-3 text-sm font-medium text-white/85 hover:text-white hover:bg-white/[0.08] transition"
    >
      <RowIcon className="w-4 h-4 text-white/55 shrink-0" />
      <span className="flex-1 text-left truncate">{label}</span>
      {value && <span className="text-xs text-white/50 tabular-nums">{value}</span>}
    </button>
  );
  const once = (run: () => void) => () => {
    setOpen(false);
    run();
  };

  return (
    <div ref={ref} className="relative">
      <button
        type="button"
        onClick={() => setOpen(open ? false : "main")}
        aria-expanded={open !== false}
        title={pick("Plus d'options", "More options", "Más opciones", "Mehr Optionen", "Więcej opcji")}
        className={`w-12 h-12 ${round ? "rounded-full bg-black/45" : "rounded-2xl bg-white/[0.12]"} hover:bg-white/20 flex items-center justify-center text-white transition`}
      >
        <MoreHorizontal className="w-[18px] h-[18px]" />
      </button>
      {open && (
        // Upwards: the button sits at the bottom of the header.
        <div data-pad-scope className="absolute left-0 bottom-[56px] z-20 w-72 rounded-2xl bg-zinc-900 p-1.5 shadow-[0_24px_64px_rgba(0,0,0,0.85)]">
          {open === "collections" ? (
            <CollectionList gameId={game.id} collections={collections} onChange={onChangeCollections} onClose={() => setOpen(false)} />
          ) : (
            <>
              {row(
                FolderPlus,
                pick("Collections", "Collections", "Colecciones", "Sammlungen", "Kolekcje"),
                () => setOpen("collections"),
                inCollections > 0 ? String(inCollections) : undefined
              )}
              {onCustomize &&
                row(ImagePlus, pick("Changer les images", "Change images", "Cambiar imágenes", "Bilder ändern", "Zmień obrazy"), once(onCustomize))}
              {onResetHero &&
                row(RotateCcw, pick("Rétablir le fond d'origine", "Restore the original background", "Restaurar el fondo original", "Originalhintergrund wiederherstellen", "Przywróć oryginalne tło"), once(onResetHero))}
              {row(
                onHome ? EyeOff : Eye,
                onHome
                  ? pick("Masquer de l'accueil", "Hide from Home", "Ocultar del inicio", "Auf Startseite ausblenden", "Ukryj na stronie głównej")
                  : pick("Afficher sur l'accueil", "Show on Home", "Mostrar en el inicio", "Auf Startseite zeigen", "Pokaż na stronie głównej"),
                once(() => onToggleHome(game, !onHome))
              )}
              {game.install_dir &&
                row(FolderOpen, pick("Ouvrir le dossier", "Open folder", "Abrir carpeta", "Ordner öffnen", "Otwórz folder"), once(() => onOpenFolder(game)))}
              {game.source === "steam" &&
                game.appid &&
                row(
                  ExternalLink,
                  pick("Page Steam", "Steam page", "Página de Steam", "Steam-Seite", "Strona Steam"),
                  once(() => void api.openLink(`https://store.steampowered.com/app/${game.appid}`).catch(() => {}))
                )}
              {website &&
                row(
                  ExternalLink,
                  pick("Site officiel", "Official website", "Sitio oficial", "Offizielle Website", "Oficjalna strona"),
                  once(() => void api.openLink(website).catch(() => {}))
                )}
            </>
          )}
        </div>
      )}
    </div>
  );
}
