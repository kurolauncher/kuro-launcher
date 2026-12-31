import { useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { Download, Gamepad2, Home, LibraryBig, Minimize, Play, Square, Star, type Icon } from "./icons";
import type { Game, GameCollection, SteamProfile } from "../types";
import { formatLastPlayed, formatPlaytime, resolveImageSrc } from "../lib/tauri";
import { fallbackArt } from "../lib/fallbackArt";
import { PLATFORM_LABELS } from "../lib/platforms";
import { movePadFocus } from "../lib/gamepadNav";
import { PadHints, usePadKind } from "../lib/padGlyphs";
import { useI18n } from "../lib/i18n";
import { BrandLogo } from "./BrandLogo";
import { GameCover, gameHeroSrc, gameLogoSrc } from "./GameCover";

interface Shelf {
  id: string;
  title: string;
  games: Game[];
}

interface BigScreenViewProps {
  games: Game[];
  collections: GameCollection[];
  runningGameIds: Set<string>;
  profile: SteamProfile | null;
  onPlay: (game: Game) => void;
  onStop: (game: Game) => void;
  onFocusGame: (game: Game) => void;
  onToggleFavorite: (game: Game) => void;
  onExit: () => void;
  /** Mouse hover focuses the card; off, only a click or controller/keyboard focus does. */
  hoverSelect?: boolean;
  /** Controller navigation is on: show what the pad's buttons do. */
  padEnabled?: boolean;
}

const ROUND =
  "w-14 h-14 rounded-2xl bg-white/[0.12] hover:bg-white/20 inline-flex items-center justify-center outline-none transition focus-visible:ring-[3px] focus-visible:ring-white";

/** Fullscreen, controller-first library: one focused game on top, shelves below. */
export function BigScreenView({
  games,
  collections,
  runningGameIds,
  profile,
  onPlay,
  onStop,
  onFocusGame,
  onToggleFavorite,
  onExit,
  hoverSelect = false,
  padEnabled = true,
}: BigScreenViewProps) {
  const { pick, lang } = useI18n();
  const padKind = usePadKind();
  const [tab, setTab] = useState<"home" | "library">("home");
  const [focusedId, setFocusedId] = useState<string | null>(null);
  // The same game can sit in several shelves: highlight only the card in use.
  const [activeCard, setActiveCard] = useState<string | null>(null);
  const [now, setNow] = useState(() => new Date());
  const [logoFailed, setLogoFailed] = useState<string | null>(null);
  const rootRef = useRef<HTMLDivElement>(null);
  const playRef = useRef<HTMLButtonElement>(null);
  const focusPlayNext = useRef(false);

  const byName = useMemo(() => [...games].sort((a, b) => a.name.localeCompare(b.name)), [games]);

  const shelves = useMemo<Shelf[]>(() => {
    const recent = [...games]
      .filter((g) => g.last_played > 0)
      .sort((a, b) => b.last_played - a.last_played)
      .slice(0, 16);
    const list: Shelf[] = [
      {
        id: "recent",
        title: pick("Joués récemment", "Recently played", "Jugados recientemente", "Zuletzt gespielt", "Ostatnio grane"),
        games: recent.length > 0 ? recent : byName.slice(0, 16),
      },
    ];
    const favorites = byName.filter((g) => g.is_favorite);
    if (favorites.length > 0) {
      list.push({ id: "fav", title: pick("Favoris", "Favorites", "Favoritos", "Favoriten", "Ulubione"), games: favorites });
    }
    const byId = new Map(games.map((g) => [g.id, g]));
    for (const c of collections) {
      const items = c.game_ids.map((id) => byId.get(id)).filter((g): g is Game => Boolean(g));
      if (items.length > 0) list.push({ id: `col_${c.id}`, title: c.name, games: items });
    }
    return list;
  }, [games, byName, collections, pick]);

  const focused = useMemo(
    () => games.find((g) => g.id === focusedId) ?? shelves[0]?.games[0] ?? null,
    [games, focusedId, shelves]
  );
  const running = focused ? runningGameIds.has(focused.id) : false;

  useEffect(() => {
    const t = window.setInterval(() => setNow(new Date()), 15_000);
    return () => window.clearInterval(t);
  }, []);

  // Start on the first card (or Play, after picking a game in the library)
  // so a controller works right away.
  useEffect(() => {
    if (focusPlayNext.current) {
      focusPlayNext.current = false;
      playRef.current?.focus({ preventScroll: true });
      return;
    }
    const first = rootRef.current?.querySelector<HTMLElement>("[data-pad-card]");
    first?.focus({ preventScroll: true });
  }, [tab]);

  // Arrows move focus like the pad; Escape steps back, then leaves.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const dirs: Record<string, "up" | "down" | "left" | "right"> = {
        ArrowUp: "up",
        ArrowDown: "down",
        ArrowLeft: "left",
        ArrowRight: "right",
      };
      if (dirs[e.key]) {
        e.preventDefault();
        e.stopImmediatePropagation();
        movePadFocus(dirs[e.key]);
      } else if (e.key === "Escape") {
        e.preventDefault();
        e.stopImmediatePropagation();
        if (tab === "library") setTab("home");
        else onExit();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [tab, onExit]);

  const selectCard = (game: Game) => {
    setFocusedId(game.id);
    if (tab === "library") {
      focusPlayNext.current = true;
      setTab("home");
      return;
    }
    playRef.current?.focus({ preventScroll: true });
    rootRef.current?.querySelector("[data-bs-scroll]")?.scrollTo({ top: 0, behavior: "smooth" });
  };

  const playOrReturn = (game: Game) => (runningGameIds.has(game.id) ? onFocusGame(game) : onPlay(game));

  // Clicked by the pad's West and North buttons (lib/gamepadNav.ts).
  const padActions = (game: Game) => (
    <>
      <span data-pad-action="play" className="hidden" onClick={(e) => { e.stopPropagation(); playOrReturn(game); }} />
      <span data-pad-action="favorite" className="hidden" onClick={(e) => { e.stopPropagation(); onToggleFavorite(game); }} />
    </>
  );

  const card = (game: Game, shelfId: string, size: "row" | "grid") => {
    const cardKey = `${shelfId}:${game.id}`;
    const active = activeCard ? activeCard === cardKey : focused?.id === game.id && shelfId === shelves[0]?.id;
    const pointAt = () => {
      setFocusedId(game.id);
      setActiveCard(cardKey);
    };
    return (
      <div key={cardKey} className={size === "row" ? "shrink-0 w-[clamp(128px,9.6vw,200px)]" : "min-w-0"}>
        <button
          type="button"
          data-pad-card
          onFocus={(e) => {
            pointAt();
            const el = e.currentTarget;
            // The first row belongs to the first screen: back to its top, so the
            // game's logo is never cut.
            if (size === "row" && shelfId === shelves[0]?.id) {
              const row = el.parentElement?.parentElement;
              row?.scrollTo({ left: el.parentElement!.offsetLeft - (row.clientWidth - el.offsetWidth) / 2, behavior: "smooth" });
              el.closest("[data-bs-scroll]")?.scrollTo({ top: 0, behavior: "smooth" });
            } else {
              el.scrollIntoView({ block: "nearest", inline: "center", behavior: "smooth" });
            }
          }}
          onMouseEnter={hoverSelect ? pointAt : undefined}
          onClick={() => selectCard(game)}
          aria-label={game.name}
          className={`relative block w-full aspect-[2/3] rounded-2xl overflow-hidden bg-zinc-900 outline-none scroll-my-24 transition-[transform,opacity] duration-200 ${
            active ? "scale-[1.05] ring-[3px] ring-white" : "opacity-70 hover:opacity-100"
          }`}
        >
          <GameCover game={game} />
          {runningGameIds.has(game.id) && (
            <span className="absolute top-2.5 left-2.5 px-2.5 py-1 rounded-lg bg-white text-zinc-950 text-xs font-bold">
              {pick("En cours", "Running", "En curso", "Läuft", "Uruchomiona")}
            </span>
          )}
          {padActions(game)}
        </button>
        {/* Always there, so nothing moves when another card is picked. */}
        <div
          className={`mt-4 h-5 truncate text-center text-sm font-semibold transition-opacity duration-150 ${
            active || size === "grid" ? "opacity-100" : "opacity-0"
          } ${active ? "text-white" : "text-white/55"}`}
        >
          {game.name}
        </div>
      </div>
    );
  };

  const shelfRow = (shelf: Shelf) => (
    <section key={shelf.id}>
      <h2 className="px-[4vw] mb-2 text-lg font-semibold text-white">{shelf.title}</h2>
      <div className="relative flex gap-5 overflow-x-auto no-scrollbar px-[4vw] pt-3">
        {shelf.games.map((g) => card(g, shelf.id, "row"))}
      </div>
    </section>
  );

  const tabBtn = (id: "home" | "library", TabIcon: Icon, label: string) => {
    const active = tab === id;
    return (
      <button
        type="button"
        role="tab"
        aria-selected={active}
        data-pad-skip
        onClick={() => setTab(id)}
        className={`h-11 px-5 rounded-xl inline-flex items-center gap-2.5 text-base font-semibold transition-colors duration-150 ${
          active ? "bg-white/[0.14] text-white" : "text-white/50 hover:text-white"
        }`}
      >
        <TabIcon className="w-5 h-5" />
        {label}
      </button>
    );
  };

  const uninstalled = Boolean(focused && focused.source === "steam" && !focused.install_dir);
  const hints = padEnabled && padKind !== null;
  const logo = focused ? gameLogoSrc(focused) : null;
  const clock = now.toLocaleTimeString(lang === "en" ? "en-US" : lang, { hour: "2-digit", minute: "2-digit" });

  return (
    <motion.div
      ref={rootRef}
      data-pad-scope
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0 }}
      transition={{ duration: 0.2 }}
      className="fixed inset-0 z-[80] bg-zinc-950 text-white overflow-hidden"
    >
      {/* Backdrop of the focused game */}
      <AnimatePresence initial={false}>
        {focused && (
          <motion.img
            key={focused.id}
            src={gameHeroSrc(focused)}
            alt=""
            draggable={false}
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.45 }}
            onError={(e) => {
              const fb = resolveImageSrc(focused.cover_url) || fallbackArt(focused);
              if (e.currentTarget.src !== fb) e.currentTarget.src = fb;
            }}
            className="absolute inset-0 w-full h-full object-cover"
          />
        )}
      </AnimatePresence>
      <div className="absolute inset-0 bg-gradient-to-r from-zinc-950/80 via-zinc-950/30 to-transparent" />
      <div className="absolute inset-0 bg-gradient-to-t from-zinc-950 from-15% via-zinc-950/55 to-transparent" />
      {/* The library is a page to read, not a game on show. */}
      <div className={`absolute inset-0 bg-zinc-950 transition-opacity duration-200 ${tab === "library" ? "opacity-90" : "opacity-0"}`} />

      {/* Top bar */}
      <header data-tauri-drag-region className="relative z-10 h-[88px] pt-6 px-[4vw] grid grid-cols-[1fr_auto_1fr] items-center">
        <BrandLogo className="w-9 h-9" />
        <div className="flex items-center gap-1 rounded-2xl bg-zinc-900 p-1.5 shadow-[0_10px_30px_rgba(0,0,0,0.5)]">
          {tabBtn("home", Home, pick("Accueil", "Home", "Inicio", "Start", "Start"))}
          {tabBtn("library", LibraryBig, pick("Bibliothèque", "Library", "Biblioteca", "Bibliothek", "Biblioteka"))}
        </div>
        <div className="justify-self-end flex items-center gap-4">
          <span className="text-2xl font-semibold tabular-nums text-white">{clock}</span>
          {profile?.avatar_url && (
            <img src={resolveImageSrc(profile.avatar_url)} alt="" className="w-11 h-11 rounded-2xl object-cover" title={profile.persona_name} />
          )}
          <button
            type="button"
            onClick={onExit}
            title={pick("Quitter le plein écran (Échap)", "Exit fullscreen (Esc)", "Salir de pantalla completa (Esc)", "Vollbild beenden (Esc)", "Zamknij pełny ekran (Esc)")}
            aria-label={pick("Quitter le plein écran (Échap)", "Exit fullscreen (Esc)", "Salir de pantalla completa (Esc)", "Vollbild beenden (Esc)", "Zamknij pełny ekran (Esc)")}
            className="w-11 h-11 rounded-2xl bg-zinc-900 hover:bg-zinc-800 flex items-center justify-center text-white/70 hover:text-white transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-white"
          >
            <Minimize className="w-[18px] h-[18px]" />
          </button>
        </div>
      </header>

      <div data-bs-scroll className="relative z-10 h-[calc(100vh-88px)] overflow-y-auto no-scrollbar">
        {tab === "home" ? (
          <>
            {/* First screen: the game and one row. The other rows are further down. */}
            <div className={`min-h-full flex flex-col justify-end gap-[4.5vh] ${hints ? "pb-20" : "pb-6"}`}>
              {focused && (
                <section data-pad-actions className="px-[4vw] pt-6">
                  {padActions(focused)}
                  {logo && logoFailed !== focused.id ? (
                    <img
                      key={focused.id}
                      src={logo}
                      alt={focused.name}
                      onError={() => setLogoFailed(focused.id)}
                      className="max-h-[18vh] max-w-[36vw] object-contain object-left drop-shadow-[0_6px_24px_rgba(0,0,0,0.6)]"
                    />
                  ) : (
                    <h1 className="text-[clamp(2.2rem,4.5vw,4.5rem)] font-extrabold leading-none tracking-tight max-w-[50vw]">
                      {focused.name}
                    </h1>
                  )}
                  <div className="mt-5 flex flex-wrap items-center gap-x-5 gap-y-1 text-base text-white/70">
                    <span className="font-semibold text-white">{PLATFORM_LABELS[focused.source] ?? focused.source}</span>
                    {focused.playtime_minutes > 0 && <span>{formatPlaytime(focused.playtime_minutes)}</span>}
                    {focused.last_played > 0 && <span>{formatLastPlayed(focused.last_played)}</span>}
                  </div>
                  <div className="mt-6 flex items-center gap-3">
                    <button
                      ref={playRef}
                      type="button"
                      onClick={() => playOrReturn(focused)}
                      className="h-14 px-10 rounded-2xl bg-white text-zinc-950 inline-flex items-center gap-3 text-lg font-bold outline-none transition hover:bg-zinc-200 focus-visible:ring-[3px] focus-visible:ring-white focus-visible:ring-offset-4 focus-visible:ring-offset-zinc-950"
                    >
                      {running ? <Gamepad2 className="w-6 h-6" /> : uninstalled ? <Download className="w-5 h-5" /> : <Play className="w-5 h-5 fill-current" />}
                      {running
                        ? pick("Revenir au jeu", "Back to game", "Volver al juego", "Zurück zum Spiel", "Wróć do gry")
                        : uninstalled
                          ? pick("Installer", "Install", "Instalar", "Installieren", "Zainstaluj")
                          : pick("Jouer", "Play", "Jugar", "Spielen", "Graj")}
                    </button>
                    {running && (
                      <button
                        type="button"
                        onClick={() => onStop(focused)}
                        title={pick("Arrêter", "Stop", "Detener", "Beenden", "Zatrzymaj")}
                        className={ROUND}
                      >
                        <Square className="w-4 h-4 fill-current" />
                      </button>
                    )}
                    <button
                      type="button"
                      onClick={() => onToggleFavorite(focused)}
                      title={pick("Favori", "Favorite", "Favorito", "Favorit", "Ulubione")}
                      className={ROUND}
                    >
                      <Star className={`w-5 h-5 ${focused.is_favorite ? "fill-white text-white" : "text-white/80"}`} />
                    </button>
                  </div>
                </section>
              )}
              {shelves[0] && shelfRow(shelves[0])}
            </div>
            {shelves.length > 1 && <div className={`space-y-8 pt-2 ${hints ? "pb-28" : "pb-16"}`}>{shelves.slice(1).map(shelfRow)}</div>}
          </>
        ) : (
          <div className={`px-[4vw] pt-8 ${hints ? "pb-28" : "pb-16"}`}>
            <h2 className="mb-6 text-3xl font-bold tracking-tight">
              {pick("Tous les jeux", "All games", "Todos los juegos", "Alle Spiele", "Wszystkie gry")}
              <span className="ml-3 text-base font-medium text-white/45">{byName.length}</span>
            </h2>
            <div className="grid gap-x-6 gap-y-6 grid-cols-[repeat(auto-fill,minmax(clamp(140px,10vw,210px),1fr))]">
              {byName.map((g) => card(g, "all", "grid"))}
            </div>
          </div>
        )}
      </div>

      {hints && (
        <footer className="absolute inset-x-0 bottom-0 z-20 px-[4vw] pt-10 pb-5 bg-gradient-to-t from-zinc-950 via-zinc-950/85 to-transparent pointer-events-none">
          <PadHints
            kind={padKind}
            hints={[
              { buttons: ["south"], label: pick("Choisir", "Select", "Elegir", "Auswählen", "Wybierz") },
              {
                buttons: ["west"],
                label: running
                  ? pick("Revenir au jeu", "Back to game", "Volver al juego", "Zurück zum Spiel", "Wróć do gry")
                  : pick("Jouer", "Play", "Jugar", "Spielen", "Graj"),
              },
              { buttons: ["north"], label: pick("Favori", "Favorite", "Favorito", "Favorit", "Ulubione") },
              {
                buttons: ["east"],
                label: tab === "library" ? pick("Retour", "Back", "Atrás", "Zurück", "Wstecz") : pick("Quitter", "Exit", "Salir", "Beenden", "Wyjdź"),
              },
              { buttons: ["l1", "r1"], label: pick("Changer d'onglet", "Switch tab", "Cambiar pestaña", "Tab wechseln", "Zmień zakładkę") },
            ]}
          />
        </footer>
      )}
    </motion.div>
  );
}
