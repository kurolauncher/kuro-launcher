import { memo, useDeferredValue, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode, type RefObject } from "react";
import { motion } from "framer-motion";
import { Check, ChevronDown, Dices, Download, Gamepad2, LayoutGrid, List, MoreHorizontal, Play, Plus, RotateCw, Square, Star, type Icon } from "./icons";
import type { Game, GameCollection, GameSource, LibrarySortMode } from "../types";
import { formatLastPlayed, formatPlaytime, formatSize, resolveImageSrc } from "../lib/tauri";
import { PLATFORM_LABELS, PLATFORM_ORDER } from "../lib/platforms";
import { CollectionMenu } from "./CollectionMenu";
import { CollectionSidebar } from "./CollectionSidebar";
import { GameCover } from "./GameCover";
import { GamePicker } from "./GamePicker";
import { dlog } from "../lib/debug";
import { fallbackArt } from "../lib/fallbackArt";
import { OVERLAY_FADE } from "../lib/overlayMotion";
import { ESCAPE_LAYER, useEscape } from "../lib/escape";
import { useI18n } from "../lib/i18n";

type FilterKind = "all" | "favorites" | GameSource;

interface LibraryGridProps {
  games: Game[];
  uninstalledGames?: Game[];
  showUninstalled?: boolean;
  loadingUninstalled?: boolean;
  onToggleShowUninstalled?: () => void;
  runningGameIds: Set<string>;
  initialFilter?: FilterKind;
  defaultSort?: LibrarySortMode;
  hasFriendsDock: boolean;
  onSelectGame: (game: Game) => void;
  /** Opens the game's details page. */
  onOpenDetails?: (game: Game) => void;
  onPlayGame: (game: Game) => void;
  onStopGame: (game: Game) => void;
  onFocusGame: (game: Game) => void;
  onToggleFavorite: (game: Game) => void;
  collections: GameCollection[];
  onChangeCollections: (next: GameCollection[]) => void;
  onDeleteCollection: (id: string) => void;
  onOpenSettings: () => void;
  onClose: () => void;
  onRefresh?: () => void;
  refreshing?: boolean;
}

type CardProps = Parameters<typeof LibraryCardInner>[0];

// Grid geometry, in px. Everything is computed from the width: measuring cards
// would force a layout of the whole page on every scrolled row.
const GAP_X = 24;
const GAP_Y = 24;
const MIN_COL = 150;
/** Name and info line under a cover. */
const CARD_TEXT = 48;
const LIST_ROW = 72;
const OVERSCAN_ROWS = 2;

/**
 * Renders only the rows of `items` near the scroller's viewport, so a 500+ game
 * library paints a few dozen cards, not all. Each card is placed on its own:
 * a new row never moves, or re-lays out, the ones already there.
 */
function VirtualGrid<T extends { id: string }>({
  items,
  scroller,
  list = false,
  render,
}: {
  items: T[];
  scroller: RefObject<HTMLDivElement | null>;
  /** One full-width row per item instead of cards. */
  list?: boolean;
  render: (item: T) => ReactNode;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  const [range, setRange] = useState<[number, number]>([0, 0]);
  const cols = list ? 1 : Math.max(1, Math.floor((width + GAP_X) / (MIN_COL + GAP_X)));
  const colW = list ? width : (width - GAP_X * (cols - 1)) / cols;
  const cardH = list ? LIST_ROW : Math.round(colW * 1.5) + CARD_TEXT;
  const rowH = list ? LIST_ROW : cardH + GAP_Y;
  const rows = Math.ceil(items.length / cols);

  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    setWidth(el.clientWidth);
    const ro = new ResizeObserver(([entry]) => setWidth(Math.round(entry.contentRect.width)));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  useLayoutEffect(() => {
    const sc = scroller.current;
    if (!sc || !width) return;
    let raf = 0;
    const update = () => {
      raf = 0;
      const el = ref.current;
      if (!el) return;
      const top = el.getBoundingClientRect().top - sc.getBoundingClientRect().top;
      const a = Math.min(rows, Math.max(0, Math.floor(-top / rowH) - OVERSCAN_ROWS));
      const b = Math.max(a, Math.min(rows, Math.ceil((sc.clientHeight - top) / rowH) + OVERSCAN_ROWS));
      setRange((r) => (r[0] === a && r[1] === b ? r : [a, b]));
    };
    const onScroll = () => {
      if (!raf) raf = requestAnimationFrame(update);
    };
    update();
    sc.addEventListener("scroll", onScroll, { passive: true });
    window.addEventListener("resize", onScroll);
    return () => {
      cancelAnimationFrame(raf);
      sc.removeEventListener("scroll", onScroll);
      window.removeEventListener("resize", onScroll);
    };
  }, [scroller, width, rowH, rows]);

  const first = range[0] * cols;
  return (
    <div ref={ref} className="relative" style={{ height: Math.max(0, rows * rowH - (list ? 0 : GAP_Y)) }}>
      {items.slice(first, range[1] * cols).map((item, i) => {
        const n = first + i;
        return (
          <div
            key={item.id}
            className="absolute"
            style={{
              left: (n % cols) * (colW + GAP_X),
              top: Math.floor(n / cols) * rowH,
              width: colW,
              height: cardH,
              contain: "layout style size",
            }}
          >
            {render(item)}
          </div>
        );
      })}
    </div>
  );
}

/** Cards re-render only when what they show changes. Their callbacks are
 * fresh closures each parent render, but they go through the grid's latest-props
 * ref, so a skipped re-render never calls a stale handler. */
const LibraryCard = memo(LibraryCardInner, (a: CardProps, b: CardProps) =>
  a.game === b.game &&
  a.isRunning === b.isRunning &&
  a.dragFrom === b.dragFrom &&
  a.info === b.info
);

function LibraryCardInner({
  game,
  isRunning,
  onSelect,
  onPlay,
  onStop,
  onFocus,
  onToggleFavorite,
  dragFrom,
  info,
}: {
  game: Game;
  isRunning: boolean;
  onSelect: () => void;
  onPlay: () => void;
  onStop: () => void;
  onFocus: () => void;
  onToggleFavorite: () => void;
  /** Section the card sits in (grouped view): makes it draggable. */
  dragFrom?: string;
  /** Line under the name: what the library is sorted by. */
  info: string;
}) {
  const { pick } = useI18n();
  const [imgIdx, setImgIdx] = useState(0);
  // The buttons exist only on the card in use: hundreds of hidden ones made scrolling heavy.
  const [active, setActive] = useState(false);

  const candidates = useMemo(() => {
    const raw: string[] = [];
    if (game.cover_url) raw.push(resolveImageSrc(game.cover_url));
    if (game.icon_url) raw.push(resolveImageSrc(game.icon_url));
    if (game.hero_url) raw.push(resolveImageSrc(game.hero_url));
    if (game.source === "steam" && game.appid) {
      raw.push(
        `https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/${game.appid}/library_600x900.jpg`
      );
      raw.push(
        `https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/${game.appid}/header.jpg`
      );
    }
    raw.push(fallbackArt(game));
    return Array.from(new Set(raw.filter(Boolean)));
  }, [game.id, game.name, game.cover_url, game.icon_url, game.hero_url, game.source, game.appid]);

  useEffect(() => {
    setImgIdx(0);
  }, [game.id, candidates]);

  const src = imgIdx < candidates.length ? candidates[imgIdx] : "";

  const isUninstalledSteam = game.source === "steam" && !game.install_dir;

  return (
    <div
      onMouseEnter={() => setActive(true)}
      onMouseLeave={(e) => setActive(e.currentTarget.contains(document.activeElement))}
      onFocus={() => setActive(true)}
      onBlur={(e) => setActive(e.currentTarget.matches(":hover"))}
      onClick={onSelect}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onSelect();
        }
      }}
      role="button"
      tabIndex={0}
      aria-label={game.name}
      data-pad-card
      draggable={dragFrom !== undefined}
      onDragStart={(e) => {
        if (dragFrom === undefined) return;
        e.dataTransfer.setData("application/x-kuro-game", JSON.stringify({ id: game.id, from: dragFrom }));
        e.dataTransfer.effectAllowed = "move";
      }}
      className="group cursor-pointer flex flex-col rounded-xl focus:outline-none"
    >
      <div className="relative aspect-[2/3] rounded-xl overflow-hidden bg-white/[0.04] transition-transform duration-150 ease-out group-hover:scale-[1.03] group-focus:scale-[1.03]">
        {src ? (
          <img
            src={src}
            alt={game.name}
            onError={() => setImgIdx((prev) => prev + 1)}
            draggable={false}
            // Covers are small cached thumbnails now, so lazy loading keeps up and
            // a library of 1000+ games doesn't fetch and decode everything at once.
            loading="lazy"
            decoding="async"
            className={`w-full h-full object-cover ${isUninstalledSteam ? "opacity-50 group-hover:opacity-100" : ""}`}
          />
        ) : (
          <div className="w-full h-full flex flex-col items-center justify-center p-4 text-center bg-zinc-900/80">
            <Gamepad2 className="w-7 h-7 text-white/25 mb-2" />
            <span className="text-xs font-medium text-white/60 line-clamp-2">
              {game.name}
            </span>
          </div>
        )}

        {/* Minecraft instance icon (Prism / CurseForge / Modrinth) */}
        {game.id.startsWith("mc_") && game.icon_url && game.icon_url !== game.cover_url && (
          <img
            src={resolveImageSrc(game.icon_url)}
            alt=""
            loading="lazy"
            decoding="async"
            onError={(e) => (e.currentTarget.style.display = "none")}
            className="absolute top-[27%] left-1/2 -translate-x-1/2 w-[46%] aspect-square rounded-2xl object-cover ring-1 ring-white/25 shadow-xl bg-black/40"
          />
        )}

        {active && <div className="absolute inset-0 bg-gradient-to-t from-black/50 to-transparent" />}

        {/* Favorite toggle */}
        {(active || game.is_favorite) && (
        <button
          data-pad-skip
          data-pad-action="favorite"
          tabIndex={-1}
          onClick={(e) => {
            e.stopPropagation();
            onToggleFavorite();
          }}
          title={
            game.is_favorite
              ? pick("Retirer des favoris", "Remove from favorites", "Quitar de favoritos", "Aus Favoriten entfernen", "Usuń z ulubionych")
              : pick("Ajouter aux favoris", "Add to favorites", "Añadir a favoritos", "Zu Favoriten hinzufügen", "Dodaj do ulubionych")
          }
          className={`absolute top-2.5 right-2.5 w-7 h-7 rounded-full flex items-center justify-center ${
            game.is_favorite
              ? "bg-black/60 text-amber-400"
              : "bg-black/50 text-white/75 hover:text-white"
          }`}
        >
          <Star
            className={`w-3.5 h-3.5 ${game.is_favorite ? "fill-amber-400" : ""}`}
          />
        </button>
        )}

        {/* Minimal Play / Stop action */}
        {isRunning ? (
          <div className="absolute bottom-2.5 right-2.5 flex items-center gap-1.5">
            <button
              data-pad-skip
              tabIndex={-1}
              onClick={(e) => {
                e.stopPropagation();
                onStop();
              }}
              title={`${pick("Arrêter", "Stop", "Detener", "Beenden", "Zatrzymaj")} ${game.name}`}
              className="w-7 h-7 rounded-full bg-black/70 text-white flex items-center justify-center shadow-lg hover:bg-black"
            >
              <Square className="w-2.5 h-2.5 fill-current rounded-[2px]" strokeWidth={2} />
            </button>
            <button
              data-pad-skip
              data-pad-action="play"
              tabIndex={-1}
              onClick={(e) => {
                e.stopPropagation();
                onFocus();
              }}
              title={pick("Revenir au jeu", "Back to game", "Volver al juego", "Zurück zum Spiel", "Wróć do gry")}
              className="w-9 h-9 rounded-full bg-white text-zinc-950 flex items-center justify-center shadow-lg hover:bg-zinc-100"
            >
              <Gamepad2 className="w-4 h-4" strokeWidth={2} />
            </button>
          </div>
        ) : !active ? null : isUninstalledSteam ? (
          <button
            data-pad-skip
            data-pad-action="play"
            tabIndex={-1}
            onClick={(e) => {
              e.stopPropagation();
              onPlay();
            }}
            title={pick(
              `Non téléchargé — cliquer pour installer ${game.name} sur Steam`,
              `Not downloaded — click to install ${game.name} on Steam`
            )}
            className="absolute bottom-2.5 right-2.5 h-8 px-3 rounded-full bg-black/85 border border-white/20 text-white text-[11px] font-semibold inline-flex items-center gap-1.5 hover:bg-white hover:text-zinc-950 transition-colors"
          >
            <Download className="w-3.5 h-3.5" />
            <span>{pick("Installer", "Install", "Instalar", "Installieren")}</span>
          </button>
        ) : (
          <button
            data-pad-skip
            data-pad-action="play"
            tabIndex={-1}
            onClick={(e) => {
              e.stopPropagation();
              onPlay();
            }}
            title={`${pick("Lancer", "Launch", "Iniciar", "Starten", "Uruchom")} ${game.name}`}
            className="absolute bottom-2.5 right-2.5 w-9 h-9 rounded-full bg-white text-zinc-950 flex items-center justify-center shadow-lg"
          >
            <Play className="w-3.5 h-3.5 fill-current ml-0.5" />
          </button>
        )}
      </div>

      <span className="mt-2 text-sm leading-5 font-medium text-white/85 group-hover:text-white truncate">{game.name}</span>
      <span className={`text-xs leading-[18px] truncate ${isRunning ? "text-emerald-300" : "text-white/50"}`}>
        {isRunning ? pick("En cours", "Running", "En curso", "Läuft", "Uruchomiona") : info}
      </span>
    </div>
  );
}

export function LibraryGrid({
  games,
  uninstalledGames = [],
  showUninstalled = false,
  loadingUninstalled = false,
  onToggleShowUninstalled,
  runningGameIds,
  initialFilter = "all",
  defaultSort = "recent",
  hasFriendsDock,
  onSelectGame,
  onOpenDetails,
  onPlayGame,
  onStopGame,
  onFocusGame,
  onToggleFavorite,
  collections,
  onChangeCollections,
  onDeleteCollection,
  onOpenSettings,
  onClose,
  onRefresh,
  refreshing = false,
}: LibraryGridProps) {
  useEffect(() => {
    dlog("mount", "LibraryGrid mounted");
    return () => dlog("mount", "LibraryGrid unmounted");
  }, []);
  const { pick } = useI18n();
  const [search, setSearch] = useState("");
  const [filter, setFilter] = useState<FilterKind>(initialFilter);
  const [sort, setSort] = useState<LibrarySortMode>(defaultSort);
  const [activeCollection, setActiveCollection] = useState<string | null>(null);
  const [grouped, setGrouped] = useState<boolean>(() => {
    try {
      return localStorage.getItem("kuro_library_grouped") === "1";
    } catch {
      return false;
    }
  });
  const toggleGrouped = () => {
    setGrouped((g) => {
      try {
        localStorage.setItem("kuro_library_grouped", g ? "0" : "1");
      } catch {
        // Ignore storage error
      }
      return !g;
    });
  };
  const [displayMode, setDisplayMode] = useState<"grid" | "list">(() => {
    try {
      return localStorage.getItem("kuro_library_view") === "list" ? "list" : "grid";
    } catch {
      return "grid";
    }
  });

  const handleSetDisplayMode = (next: "grid" | "list") => {
    setDisplayMode(next);
    try {
      localStorage.setItem("kuro_library_view", next);
    } catch {
      // Ignore storage error
    }
  };

  useEffect(() => {
    setFilter(initialFilter);
  }, [initialFilter]);

  useEffect(() => {
    setSort(defaultSort);
  }, [defaultSort]);

  // One thing is shown at a time: everything, the favorites, a store or a collection.
  const view = activeCollection ?? filter;
  const showView = (id: string) => {
    setSearch("");
    const isCollection = collections.some((c) => c.id === id);
    setActiveCollection(isCollection ? id : null);
    setFilter(isCollection ? "all" : (id as FilterKind));
  };

  const combinedGames = useMemo(() => {
    if (!showUninstalled || uninstalledGames.length === 0) return games;
    const seen = new Set(games.map((g) => g.id));
    const extras = uninstalledGames.filter((g) => !seen.has(g.id));
    return [...games, ...extras];
  }, [games, uninstalledGames, showUninstalled]);

  // Typing stays instant: the grid follows as soon as it can.
  const query = useDeferredValue(search.trim().toLowerCase());
  const byName = useMemo(() => {
    const { compare } = new Intl.Collator(undefined, { sensitivity: "base" });
    return (a: Game, b: Game) => compare(a.name, b.name);
  }, []);
  const orderedGames = useMemo(
    () =>
      [...combinedGames].sort((a, b) => {
        if (sort === "name") return byName(a, b);
        if (sort === "playtime") return b.playtime_minutes - a.playtime_minutes || byName(a, b);
        if (sort === "size") return b.size_on_disk - a.size_on_disk || byName(a, b);
        return b.last_played - a.last_played || byName(a, b);
      }),
    [combinedGames, sort, byName]
  );
  const activeCollectionObj = collections.find((c) => c.id === activeCollection) ?? null;
  const filteredGames = useMemo(() => {
    // A search looks through the whole library, whatever is selected on the left.
    if (query) return orderedGames.filter((g) => g.name.toLowerCase().includes(query));
    if (activeCollectionObj) {
      const ids = new Set(activeCollectionObj.game_ids);
      return orderedGames.filter((g) => ids.has(g.id));
    }
    if (filter === "favorites") return orderedGames.filter((g) => g.is_favorite);
    return filter === "all" ? orderedGames : orderedGames.filter((g) => g.source === filter);
  }, [orderedGames, query, filter, activeCollectionObj]);

  // Grouped view: one section per collection, then the rest (like Steam's).
  const isGrouped = grouped && view === "all" && !query && collections.length > 0;
  const sections = useMemo(() => {
    if (!isGrouped) return [{ id: "all", name: "", games: filteredGames }];
    const placed = new Set<string>();
    // Empty collections stay listed: they are drop targets.
    const out = collections.map((c) => {
      const ids = new Set(c.game_ids);
      const games = filteredGames.filter((g) => ids.has(g.id));
      games.forEach((g) => placed.add(g.id));
      return { id: c.id, name: c.name, games };
    });
    const rest = filteredGames.filter((g) => !placed.has(g.id));
    if (rest.length > 0) {
      out.push({ id: "__rest", name: pick("Sans collection", "In no collection", "Sin colección", "Ohne Sammlung", "Bez kolekcji"), games: rest });
    }
    return out;
  }, [isGrouped, filteredGames, collections, pick]);

  const scroller = useRef<HTMLDivElement>(null);
  // Another list starts at its top.
  useLayoutEffect(() => {
    if (scroller.current) scroller.current.scrollTop = 0;
  }, [view, sort, query, displayMode]);

  // Left column: the library, then the stores when there are several.
  const { libraryViews, storeViews } = useMemo(() => {
    const bySource = new Map<GameSource, number>();
    let favorites = 0;
    for (const g of combinedGames) {
      bySource.set(g.source, (bySource.get(g.source) ?? 0) + 1);
      if (g.is_favorite) favorites += 1;
    }
    const stores = PLATFORM_ORDER.filter((src) => bySource.has(src)).map((src) => ({
      id: src as string,
      label: src === "local" ? pick("Ajoutés à la main", "Added by hand", "Añadidos a mano", "Selbst hinzugefügt", "Dodane ręcznie") : PLATFORM_LABELS[src],
      count: bySource.get(src) ?? 0,
    }));
    return {
      libraryViews: [
        { id: "all", label: pick("Tous les jeux", "All games", "Todos los juegos", "Alle Spiele", "Wszystkie gry"), count: combinedGames.length },
        { id: "favorites", label: pick("Favoris", "Favorites", "Favoritos", "Favoriten", "Ulubione"), count: favorites },
      ],
      storeViews: stores.length > 1 ? stores : [],
    };
  }, [combinedGames, pick]);

  // While scrolling, cards sliding under the pointer would each light up. A cover
  // over the grid stops that, and changes one element instead of restyling all.
  const shield = useRef<HTMLDivElement>(null);
  const scrollEnd = useRef<number | undefined>(undefined);
  const onGridScroll = () => {
    if (shield.current) shield.current.style.display = "block";
    window.clearTimeout(scrollEnd.current);
    scrollEnd.current = window.setTimeout(() => {
      if (shield.current) shield.current.style.display = "none";
    }, 120);
  };
  useEffect(() => () => window.clearTimeout(scrollEnd.current), []);

  const [picking, setPicking] = useState(false);
  const [dropTarget, setDropTarget] = useState<string | null>(null);
  const [menuOpen, setMenuOpen] = useState<"sort" | "more" | null>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  useEscape(ESCAPE_LAYER.popover, menuOpen !== null, () => setMenuOpen(null));
  useEffect(() => {
    if (!menuOpen) return;
    const onDown = (e: MouseEvent) => {
      if (!menuRef.current?.contains(e.target as Node)) setMenuOpen(null);
    };
    window.addEventListener("mousedown", onDown);
    return () => window.removeEventListener("mousedown", onDown);
  }, [menuOpen]);

  const sorts: { id: LibrarySortMode; label: string }[] = [
    { id: "recent", label: pick("Joués récemment", "Recently played", "Jugados recientemente", "Zuletzt gespielt", "Ostatnio grane") },
    { id: "playtime", label: pick("Temps de jeu", "Playtime", "Tiempo de juego", "Spielzeit", "Czas gry") },
    { id: "name", label: pick("Nom (A–Z)", "Name (A–Z)", "Nombre (A–Z)", "Name (A–Z)", "Nazwa (A–Z)") },
    { id: "size", label: pick("Taille sur le disque", "Size on disk", "Tamaño en disco", "Größe auf dem Datenträger", "Rozmiar na dysku") },
  ];

  // Under each name: the value the games are sorted by.
  const infoOf = (g: Game) => {
    if (g.source === "steam" && !g.install_dir) return pick("Non installé", "Not installed", "No instalado", "Nicht installiert", "Niezainstalowana");
    if (sort === "size") return g.size_on_disk > 0 ? formatSize(g.size_on_disk) : "—";
    if (sort === "playtime") return g.playtime_minutes > 0 ? formatPlaytime(g.playtime_minutes) : formatLastPlayed(0);
    return formatLastPlayed(g.last_played);
  };
  const title = query
    ? pick("Résultats", "Results", "Resultados", "Ergebnisse", "Wyniki")
    : (activeCollectionObj?.name ?? [...libraryViews, ...storeViews].find((v) => v.id === filter)?.label ?? "");
  const option = (key: string, label: string, on: boolean, run: () => void) => (
    <button
      key={key}
      type="button"
      role="menuitemradio"
      aria-checked={on}
      onClick={run}
      className={`w-full h-10 px-3 rounded-xl flex items-center gap-3 text-sm hover:bg-white/[0.08] ${on ? "text-white font-semibold" : "text-white/70"}`}
    >
      <span className="flex-1 text-left truncate">{label}</span>
      <Check className={`w-3.5 h-3.5 ${on ? "" : "invisible"}`} />
    </button>
  );
  const toolButton = (label: string, ToolIcon: Icon, on: boolean, run: () => void) => (
    <button
      type="button"
      onClick={run}
      title={label}
      aria-label={label}
      aria-pressed={on}
      className={`w-10 h-10 rounded-xl flex items-center justify-center transition-colors ${on ? "bg-white/[0.14] text-white" : "text-white/55 hover:text-white hover:bg-white/[0.08]"}`}
    >
      <ToolIcon className="w-[18px] h-[18px]" />
    </button>
  );
  const popover = "absolute right-0 top-12 z-30 rounded-2xl bg-zinc-900 p-1.5 shadow-[0_24px_64px_rgba(0,0,0,0.85)]";

  // The game page opens over the library: filters and scroll are kept behind it.
  const openGame = (game: Game) => {
    if (onOpenDetails) {
      onOpenDetails(game);
      return;
    }
    onSelectGame(game);
    onClose();
  };

  const latest = useRef({ openGame, onPlayGame, onStopGame, onFocusGame, onToggleFavorite });
  latest.current = { openGame, onPlayGame, onStopGame, onFocusGame, onToggleFavorite };

  return (
    <motion.section
      data-pad-scope
      variants={OVERLAY_FADE}
      initial="hidden"
      animate="shown"
      exit="leave"
      className={`fixed inset-0 z-20 flex flex-col bg-zinc-950 pt-[84px] overflow-hidden ${hasFriendsDock ? "pr-14" : ""}`}
    >
      <div className="relative flex flex-col flex-1 min-h-0">
        <div ref={scroller} onScroll={onGridScroll} className="relative flex-1 min-h-0 overflow-y-auto px-[4vw] pb-10">
          <div ref={shield} className="fixed inset-0 z-10 hidden" />
          <div className="flex items-start gap-8">
          <CollectionSidebar
            games={combinedGames}
            search={search}
            onSearch={setSearch}
            libraryViews={libraryViews}
            storeViews={storeViews}
            collections={collections}
            active={query ? null : view}
            onSelect={showView}
            onChange={onChangeCollections}
            onDelete={onDeleteCollection}
          />
          <div className="flex-1 min-w-0">
          <div className="sticky top-0 z-20 bg-zinc-950 pt-5 pb-4 flex items-center gap-1">
            <h1 className="min-w-0 flex-1 flex items-baseline gap-2.5">
              <span className="text-2xl leading-10 font-bold tracking-tight text-white truncate">{title}</span>
              <span className="text-sm text-white/50 tabular-nums shrink-0">
                {pick(
                  `${filteredGames.length} ${filteredGames.length > 1 ? "jeux" : "jeu"}`,
                  `${filteredGames.length} ${filteredGames.length === 1 ? "game" : "games"}`,
                  `${filteredGames.length} ${filteredGames.length === 1 ? "juego" : "juegos"}`,
                  `${filteredGames.length} ${filteredGames.length === 1 ? "Spiel" : "Spiele"}`,
                  `Gry: ${filteredGames.length}`
                )}
              </span>
            </h1>

            <div ref={menuRef} className="flex items-center gap-1 shrink-0">
              <div className="relative">
                <button
                  type="button"
                  onClick={() => setMenuOpen((o) => (o === "sort" ? null : "sort"))}
                  aria-expanded={menuOpen === "sort"}
                  title={pick("Trier par", "Sort by", "Ordenar por", "Sortieren nach", "Sortuj według")}
                  className="h-10 px-3.5 rounded-xl inline-flex items-center gap-2 text-sm font-medium text-white/80 hover:text-white hover:bg-white/[0.08] transition-colors"
                >
                  {sorts.find((s) => s.id === sort)?.label}
                  <ChevronDown className={`w-3.5 h-3.5 text-white/50 transition-transform duration-150 ${menuOpen === "sort" ? "rotate-180" : ""}`} />
                </button>
                {menuOpen === "sort" && (
                  <div role="menu" data-pad-scope className={`${popover} w-60`}>
                    {sorts.map((s) =>
                      option(s.id, s.label, sort === s.id, () => {
                        setSort(s.id);
                        setMenuOpen(null);
                      })
                    )}
                  </div>
                )}
              </div>
              {toolButton(pick("On joue à quoi ?", "What do we play?", "¿A qué jugamos?", "Was spielen wir?", "W co gramy?"), Dices, false, () => setPicking(true))}
              {toolButton(pick("Grille", "Grid", "Cuadrícula", "Raster", "Siatka"), LayoutGrid, displayMode === "grid", () => handleSetDisplayMode("grid"))}
              {toolButton(pick("Liste", "List", "Lista", "Liste", "Lista"), List, displayMode === "list", () => handleSetDisplayMode("list"))}
              <div className="relative">
                {toolButton(pick("Options", "Options", "Opciones", "Optionen", "Opcje"), MoreHorizontal, menuOpen === "more", () => setMenuOpen((o) => (o === "more" ? null : "more")))}
                {menuOpen === "more" && (
                  <div role="menu" data-pad-scope className={`${popover} w-72`}>
                    <button
                      type="button"
                      onClick={onOpenSettings}
                      className="w-full h-10 px-3 rounded-xl flex items-center gap-3 text-sm text-white/70 hover:text-white hover:bg-white/[0.08]"
                    >
                      <Plus className="w-4 h-4" />
                      {pick("Ajouter un jeu", "Add a game", "Añadir un juego", "Spiel hinzufügen", "Dodaj grę")}
                    </button>
                    {onRefresh && (
                      <button
                        type="button"
                        onClick={onRefresh}
                        disabled={refreshing}
                        className="w-full h-10 px-3 rounded-xl flex items-center gap-3 text-sm text-white/70 hover:text-white hover:bg-white/[0.08]"
                      >
                        <RotateCw className={`w-4 h-4 ${refreshing ? "animate-spin" : ""}`} />
                        {pick("Rechercher de nouveaux jeux", "Look for new games", "Buscar juegos nuevos", "Nach neuen Spielen suchen", "Szukaj nowych gier")}
                      </button>
                    )}
                    <div className="my-1.5 mx-3 h-px bg-white/[0.07]" />
                    {onToggleShowUninstalled &&
                      option(
                        "uninstalled",
                        loadingUninstalled
                          ? pick("Chargement…", "Loading…", "Cargando…", "Wird geladen…", "Wczytywanie…")
                          : pick("Voir aussi les jeux non installés", "Also show uninstalled games", "Ver también los no instalados", "Auch nicht installierte Spiele", "Pokaż też niezainstalowane"),
                        showUninstalled,
                        onToggleShowUninstalled
                      )}
                    {collections.length > 0 &&
                      option("grouped", pick("Regrouper par collection", "Group by collection", "Agrupar por colección", "Nach Sammlung gruppieren", "Grupuj według kolekcji"), grouped, () => {
                        toggleGrouped();
                        if (view !== "all") showView("all");
                      })}
                  </div>
                )}
              </div>
            </div>
          </div>
          <div>
          {filteredGames.length === 0 ? (
            <div className="h-full flex flex-col items-center justify-center text-center">
              <p className="py-16 text-sm text-white/45">
                {activeCollectionObj && activeCollectionObj.game_ids.length === 0 && !query
                  ? pick(
                      "Collection vide : glissez des jeux sur son nom à gauche",
                      "Empty collection: drag games onto its name on the left",
                      "Colección vacía: arrastra juegos a su nombre a la izquierda",
                      "Leere Sammlung: Spiele auf ihren Namen links ziehen",
                      "Pusta kolekcja: przeciągnij gry na jej nazwę po lewej"
                    )
                  : filter === "favorites" && !query
                    ? pick(
                        "Aucun favori : cliquez sur l'étoile d'un jeu",
                        "No favorites yet: click the star on a game",
                        "Sin favoritos: pulsa la estrella de un juego",
                        "Noch keine Favoriten: Klick auf den Stern eines Spiels",
                        "Brak ulubionych: kliknij gwiazdkę przy grze"
                      )
                  : pick("Aucun jeu trouvé", "No games found", "No se encontraron juegos", "Keine Spiele gefunden", "Nie znaleziono gier")}
              </p>
            </div>
          ) : displayMode === "grid" ? (
            <div className="flex flex-col gap-7 pb-4">
              {sections.map((sec) => (
                <section
                  key={sec.id}
                  onDragOver={(e) => {
                    if (!isGrouped || !e.dataTransfer.types.includes("application/x-kuro-game")) return;
                    e.preventDefault();
                    e.dataTransfer.dropEffect = "move";
                    if (dropTarget !== sec.id) setDropTarget(sec.id);
                  }}
                  onDragLeave={(e) => {
                    if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setDropTarget(null);
                  }}
                  onDrop={(e) => {
                    setDropTarget(null);
                    const raw = e.dataTransfer.getData("application/x-kuro-game");
                    if (!raw) return;
                    e.preventDefault();
                    const { id, from } = JSON.parse(raw) as { id: string; from: string };
                    if (!from || from === sec.id) return;
                    // Onto a collection: added (and moved out of the one it came from).
                    // Onto "In no collection": taken out of its collection.
                    onChangeCollections(
                      collections.map((c) => {
                        if (c.id === sec.id && !c.game_ids.includes(id)) return { ...c, game_ids: [...c.game_ids, id] };
                        if (c.id === from) return { ...c, game_ids: c.game_ids.filter((g) => g !== id) };
                        return c;
                      })
                    );
                  }}
                  className={`rounded-2xl transition-colors ${
                    dropTarget === sec.id ? "bg-white/[0.04] outline-dashed outline-2 outline-white/30 outline-offset-8" : ""
                  }`}
                >
                  {sec.name && (
                    <h3 className="mb-3 text-base font-semibold text-white/85">
                      {sec.name}
                      <span className="ml-2 text-sm font-medium text-white/35 tabular-nums">{sec.games.length}</span>
                      {sec.id === "__rest" && collections.length > 0 && (
                        <span className="ml-3 text-xs font-normal text-white/35">
                          {pick(
                            "Glissez un jeu sur une collection pour l'y ranger",
                            "Drag a game onto a collection to file it there",
                            "Arrastra un juego a una colección para guardarlo",
                            "Zieh ein Spiel auf eine Sammlung, um es einzuordnen",
                            "Przeciągnij grę na kolekcję, aby ją tam dodać"
                          )}
                        </span>
                      )}
                    </h3>
                  )}
                  {sec.games.length === 0 && (
                    <div className="h-28 rounded-2xl border-2 border-dashed border-white/10 flex items-center justify-center text-xs text-white/35">
                      {pick("Déposez des jeux ici", "Drop games here", "Suelta juegos aquí", "Spiele hier ablegen", "Upuść gry tutaj")}
                    </div>
                  )}
                  <VirtualGrid
                    items={sec.games}
                    scroller={scroller}
                    render={(game) => (
                      <LibraryCard
                        key={game.id}
                        game={game}
                        isRunning={runningGameIds.has(game.id)}
                        onSelect={() => {
                          latest.current.openGame(game);
                        }}
                        onPlay={() => latest.current.onPlayGame(game)}
                        onStop={() => latest.current.onStopGame(game)}
                        onFocus={() => latest.current.onFocusGame(game)}
                        onToggleFavorite={() => latest.current.onToggleFavorite(game)}
                        dragFrom={isGrouped ? sec.id : ""}
                        info={infoOf(game)}
                      />
                    )}
                  />
                </section>
              ))}
            </div>
          ) : (
            <div className="pb-6">
              <div className="grid grid-cols-[minmax(0,1fr)_110px_90px_90px_150px] items-center gap-4 px-3 pb-2 text-[11px] font-medium text-white/35">
                <span>{pick("Jeu", "Game", "Juego", "Spiel", "Gra")}</span>
                <span>{pick("Dernière session", "Last played", "Última sesión", "Zuletzt", "Ostatnio")}</span>
                <span className="text-right">{pick("Temps", "Playtime", "Tiempo", "Spielzeit", "Czas")}</span>
                <span className="text-right">{pick("Taille", "Size", "Tamaño", "Größe", "Rozmiar")}</span>
                <span />
              </div>
              {sections.map((sec) => (
                <section key={sec.id}>
                  {sec.name && (
                      <h3 className="mt-5 mb-2 px-3 text-base font-semibold text-white/85">
                        {sec.name}
                        <span className="ml-2 text-sm font-medium text-white/35 tabular-nums">{sec.games.length}</span>
                      </h3>
                  )}
                  <VirtualGrid list items={sec.games} scroller={scroller} render={(game) => {
                  const running = runningGameIds.has(game.id);
                  const isUninstalled = game.source === "steam" && !game.install_dir;
                  return (
                    <div
                      data-pad-card
                      tabIndex={0}
                      draggable
                      onDragStart={(e) => {
                        e.dataTransfer.setData("application/x-kuro-game", JSON.stringify({ id: game.id, from: isGrouped ? sec.id : "" }));
                        e.dataTransfer.effectAllowed = "move";
                      }}
                      onClick={() => openGame(game)}
                      className={`group grid grid-cols-[minmax(0,1fr)_110px_90px_90px_150px] items-center gap-4 px-3 h-[72px] rounded-xl cursor-pointer outline-none hover:bg-white/[0.06] focus:bg-white/[0.06] ${
                        isUninstalled ? "opacity-70 hover:opacity-100" : ""
                      }`}
                    >
                      <div className="flex items-center gap-3.5 min-w-0">
                        <div className="relative w-10 aspect-[2/3] rounded-md overflow-hidden bg-zinc-900 shrink-0 ">
                          <GameCover game={game} />
                        </div>
                        <div className="min-w-0">
                          <div className="text-sm font-semibold text-white/85 group-hover:text-white truncate">
                            {game.name}
                          </div>
                          <div className="mt-0.5 flex items-center gap-2 text-xs text-white/40">
                            <span>{PLATFORM_LABELS[game.source]}</span>
                            {running && (
                              <span className="px-1.5 py-px rounded-full bg-white text-zinc-950 text-[10px] font-semibold">
                                {pick("En cours", "Running", "En curso", "Läuft", "Uruchomiona")}
                              </span>
                            )}
                            {isUninstalled && (
                              <span className="text-amber-300/80">
                                {pick("Non téléchargé", "Not downloaded", "No descargado", "Nicht heruntergeladen", "Nie pobrano")}
                              </span>
                            )}
                          </div>
                        </div>
                      </div>

                      <span className="text-xs text-white/45 truncate">
                        {game.last_played > 0 ? formatLastPlayed(game.last_played) : "—"}
                      </span>
                      <span className="text-xs text-white/60 tabular-nums text-right">
                        {game.playtime_minutes > 0 ? formatPlaytime(game.playtime_minutes) : "—"}
                      </span>
                      <span className="text-xs text-white/40 tabular-nums text-right">
                        {game.size_on_disk > 0 ? formatSize(game.size_on_disk) : "—"}
                      </span>

                      <div className="flex items-center justify-end gap-1">
                        <CollectionMenu
                          gameId={game.id}
                          collections={collections}
                          onChange={onChangeCollections}
                          className="opacity-60 group-hover:opacity-100 focus-within:opacity-100 transition-opacity"
                        />
                        <button
                          type="button"
                          data-pad-action="favorite"
                          tabIndex={-1}
                          onClick={(e) => {
                            e.stopPropagation();
                            onToggleFavorite(game);
                          }}
                          title={
                            game.is_favorite
                              ? pick("Retirer des favoris", "Remove from favorites", "Quitar de favoritos", "Aus Favoriten entfernen", "Usuń z ulubionych")
                              : pick("Ajouter aux favoris", "Add to favorites", "Añadir a favoritos", "Zu Favoriten hinzufügen", "Dodaj do ulubionych")
                          }
                          className={`w-8 h-8 rounded-full flex items-center justify-center transition ${
                            game.is_favorite ? "text-white" : "text-white/40 opacity-0 group-hover:opacity-100 hover:text-white"
                          }`}
                        >
                          <Star className={`w-3.5 h-3.5 ${game.is_favorite ? "fill-white" : ""}`} />
                        </button>
                        {running && (
                          <button
                            type="button"
                            tabIndex={-1}
                            onClick={(e) => {
                              e.stopPropagation();
                              onStopGame(game);
                            }}
                            title={pick("Arrêter", "Stop", "Detener", "Beenden", "Zatrzymaj")}
                            className="w-8 h-8 rounded-full flex items-center justify-center bg-white/15 text-white hover:bg-white/25 transition"
                          >
                            <Square className="w-2.5 h-2.5 fill-current" />
                          </button>
                        )}
                        <button
                          type="button"
                          data-pad-action="play"
                          tabIndex={-1}
                          onClick={(e) => {
                            e.stopPropagation();
                            if (running) onFocusGame(game);
                            else onPlayGame(game);
                          }}
                          className={`h-8 px-4 rounded-full text-xs font-bold inline-flex items-center gap-1.5 transition ${
                            running
                              ? "bg-white/15 text-white hover:bg-white/25"
                              : "bg-white text-zinc-950 hover:bg-zinc-200 opacity-0 group-hover:opacity-100 group-focus:opacity-100"
                          }`}
                        >
                          {running ? (
                            <Gamepad2 className="w-3 h-3" />
                          ) : isUninstalled ? (
                            <Download className="w-3 h-3" />
                          ) : (
                            <Play className="w-2.5 h-2.5 fill-current" />
                          )}
                          {running
                            ? pick("Revenir", "Back", "Volver", "Zurück", "Wróć")
                            : isUninstalled
                              ? pick("Installer", "Install", "Instalar", "Installieren", "Zainstaluj")
                              : pick("Jouer", "Play", "Jugar", "Spielen", "Graj")}
                        </button>
                      </div>
                    </div>
                  );
                  }} />
                </section>
              ))}
            </div>
          )}
          </div>
          </div>
          </div>
        </div>
      </div>
      {picking && <GamePicker games={games} onPlay={onPlayGame} onOpenDetails={openGame} onClose={() => setPicking(false)} />}
    </motion.section>
  );
}
