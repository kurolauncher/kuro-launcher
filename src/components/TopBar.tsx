import { useEffect, useMemo, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Download, Maximize2, Minus, Play, Search, X } from "./icons";
import type { Game } from "../types";
import { resolveImageSrc } from "../lib/tauri";
import { PLATFORM_LABELS } from "../lib/platforms";
import { fallbackArt } from "../lib/fallbackArt";
import { useI18n } from "../lib/i18n";
import { ESCAPE_LAYER, useEscape } from "../lib/escape";
import { useDownloadStore } from "../stores/liveStores";
import { usePluginRegistry } from "../plugins/host";

interface TopBarProps {
  allGames: Game[];
  onSelectGame: (game: Game) => void;
  onPlayGame: (game: Game) => void;
  onOpenLibrary: () => void;
  onEnterBigScreen: () => void;
  onOpenDownloads?: () => void;
  downloadsOpen?: boolean;
  /** Downloads in progress; null when nothing is. */
  /** Shown first, left of the search (the classic design's quick games). */
  leading?: React.ReactNode;
  /** The profile menu. */
  children?: React.ReactNode;
}

export interface DownloadProgress {
  count: number;
  /** 0 to 100, over all of them. */
  percent: number;
}

const PILL =
  "pointer-events-auto h-11 flex items-center justify-center rounded-2xl bg-zinc-900 hover:text-white hover:bg-zinc-800 shadow-[0_10px_30px_rgba(0,0,0,0.5)] transition-colors";

export function TopBar({
  allGames,
  onSelectGame,
  onPlayGame,
  onOpenLibrary,
  onEnterBigScreen,
  onOpenDownloads,
  downloadsOpen = false,
  leading,
  children,
}: TopBarProps) {
  const { pick } = useI18n();
  const pluginItems = usePluginRegistry().topBar;
  const [searchQuery, setSearchQuery] = useState("");
  const [searchOpen, setSearchOpen] = useState(false);
  const closeSearch = () => {
    setSearchOpen(false);
    setSearchQuery("");
  };
  const searchContainerRef = useRef<HTMLDivElement>(null);
  const searchInputRef = useRef<HTMLInputElement>(null);

  useEscape(ESCAPE_LAYER.popover, searchOpen, closeSearch);

  useEffect(() => {
    const onGlobalKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        // Opening the panel focuses the box; already open: start over.
        setSearchOpen(true);
        searchInputRef.current?.focus();
        searchInputRef.current?.select();
      }
    };
    window.addEventListener("keydown", onGlobalKey);
    return () => window.removeEventListener("keydown", onGlobalKey);
  }, []);

  useEffect(() => {
    if (!searchOpen) return;
    const onPointerDown = (e: MouseEvent) => {
      if (
        searchContainerRef.current &&
        !searchContainerRef.current.contains(e.target as Node)
      ) {
        closeSearch();
      }
    };
    window.addEventListener("mousedown", onPointerDown);
    return () => window.removeEventListener("mousedown", onPointerDown);
  }, [searchOpen]);

  const searchResults = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return allGames.slice(0, 8);
    return allGames
      .filter(
        (g) =>
          g.name.toLowerCase().includes(q) ||
          PLATFORM_LABELS[g.source].toLowerCase().includes(q)
      )
      .slice(0, 10);
  }, [allGames, searchQuery]);

  const download = useDownloadStore((s) => s.download);
  const downloadsLabel = download
    ? pick(
        `Téléchargements : ${download.count} en cours, ${Math.round(download.percent)} %`,
        `Downloads: ${download.count} running, ${Math.round(download.percent)}%`,
        `Descargas: ${download.count} en curso, ${Math.round(download.percent)} %`,
        `Downloads: ${download.count} aktiv, ${Math.round(download.percent)} %`,
        `Pobieranie: ${download.count} w toku, ${Math.round(download.percent)}%`
      )
    : pick("Téléchargements", "Downloads", "Descargas", "Downloads", "Pobieranie");

  const handleMinimize = () => {
    void getCurrentWindow().minimize();
  };

  const handleClose = () => {
    void getCurrentWindow().close();
  };

  return (
    <>
      {/* Transparent Frameless Window Drag Strip */}
      <div
        data-tauri-drag-region
        className="fixed top-0 inset-x-0 h-14 z-30 select-none"
      />

      {/* Aligned Top-Right Pills + Search + Discreet Window Controls */}
      <header data-topbar className="fixed top-4 right-[4vw] z-40 flex items-center gap-2.5 pointer-events-none">
        {leading}
        {pluginItems.map(({ key, component: Item }) => (
          <div key={key} className="pointer-events-auto">
            <Item />
          </div>
        ))}
        <div ref={searchContainerRef} className="pointer-events-auto relative">
            {/* The box is in the panel below: the bar keeps its width when it opens. */}
            <button
              type="button"
              onClick={() => (searchOpen ? closeSearch() : setSearchOpen(true))}
              title={pick("Rechercher (Ctrl+K)", "Search (Ctrl+K)", "Buscar (Ctrl+K)", "Suchen (Strg+K)", "Szukaj (Ctrl+K)")}
              className={`${PILL} w-11 ${searchOpen ? "text-white" : "text-white/70"}`}
            >
              <Search className="w-[18px] h-[18px]" />
            </button>

            {searchOpen && (
              <div className="absolute right-0 top-[52px] w-80 max-h-[70vh] overflow-y-auto rounded-3xl bg-zinc-900 shadow-[0_24px_64px_rgba(0,0,0,0.85)] p-1.5 z-50">
                <div className="h-10 px-3 mb-1 flex items-center gap-2 rounded-xl bg-white/[0.08]">
                  <Search className="w-4 h-4 shrink-0 text-white/45" strokeWidth={1.85} />
                  <input
                    ref={searchInputRef}
                    autoFocus
                    type="text"
                    value={searchQuery}
                    onChange={(e) => setSearchQuery(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Escape") {
                        closeSearch();
                      } else if (e.key === "Enter" && searchResults.length > 0) {
                        onSelectGame(searchResults[0]);
                        closeSearch();
                      }
                    }}
                    placeholder={pick(
                      `Rechercher (${allGames.length})...`,
                      `Search (${allGames.length})...`,
                      `Buscar (${allGames.length})...`,
                      `Suchen (${allGames.length})...`
                    )}
                    className="flex-1 min-w-0 bg-transparent text-sm text-white placeholder:text-white/40 focus:outline-none"
                  />
                  {searchQuery && (
                    <button
                      type="button"
                      onClick={() => {
                        setSearchQuery("");
                        searchInputRef.current?.focus();
                      }}
                      className="text-white/45 hover:text-white shrink-0"
                      aria-label={pick("Effacer", "Clear", "Borrar", "Löschen", "Wyczyść")}
                    >
                      <X className="w-3.5 h-3.5" />
                    </button>
                  )}
                </div>
                <div className="px-2.5 py-1.5 flex items-center justify-between text-[11px] text-white/50">
                  <span>
                    {searchQuery.trim()
                      ? pick(`${searchResults.length} résultat(s)`, `${searchResults.length} match(es)`)
                      : pick("Tous tes jeux", "All your games")}
                  </span>
                  <button
                    type="button"
                    onClick={() => {
                      closeSearch();
                      onOpenLibrary();
                    }}
                    className="text-white/65 hover:text-white underline"
                  >
                    {pick("Bibliothèque →", "Library →")}
                  </button>
                </div>
                {searchResults.length === 0 ? (
                  <div className="px-3 py-5 text-center text-xs text-white/45">
                    {pick("Aucun jeu trouvé", "No games found")}
                  </div>
                ) : (
                  <div className="flex flex-col gap-0.5">
                    {searchResults.map((game) => {
                      const thumb =
                        resolveImageSrc(game.icon_url || game.cover_url || game.hero_url) ||
                        fallbackArt(game);
                      return (
                        <div
                          key={game.id}
                          className="group flex items-center gap-2.5 px-2 py-1.5 rounded-xl hover:bg-white/[0.08] transition-colors"
                        >
                          <button
                            type="button"
                            onClick={() => {
                              onSelectGame(game);
                              closeSearch();
                            }}
                            className="flex-1 min-w-0 flex items-center gap-2.5 text-left"
                          >
                            <div className="w-7 h-7 rounded-lg bg-zinc-900 overflow-hidden shrink-0">
                              <img src={thumb} alt="" className="w-full h-full object-cover" />
                            </div>
                            <span className="text-xs font-medium text-white truncate flex-1">
                              {game.name}
                            </span>
                            <span className="px-1.5 py-0.5 rounded bg-white/10 text-[9px] font-semibold uppercase text-white/70 shrink-0">
                              {PLATFORM_LABELS[game.source]}
                            </span>
                          </button>
                          <button
                            type="button"
                            onClick={() => {
                              onPlayGame(game);
                              closeSearch();
                            }}
                            title={pick("Lancer", "Play")}
                            className="opacity-0 group-hover:opacity-100 w-7 h-7 rounded-full bg-white text-zinc-950 flex items-center justify-center hover:bg-zinc-200 transition shrink-0"
                          >
                            <Play className="w-3 h-3 fill-current ml-0.5" />
                          </button>
                        </div>
                      );
                    })}
                  </div>
                )}
              </div>
            )}
        </div>

        {onOpenDownloads && (
          <button
            type="button"
            onClick={onOpenDownloads}
            aria-label={downloadsLabel}
            title={downloadsLabel}
            className={`${PILL} relative w-11 ${downloadsOpen ? "text-white" : "text-white/70"}`}
          >
            <Download className="w-[18px] h-[18px]" />
            {download && (
              <svg viewBox="0 0 44 44" aria-hidden="true" className="absolute inset-0 -rotate-90">
                <circle cx="22" cy="22" r="17" fill="none" stroke="currentColor" strokeOpacity="0.15" strokeWidth="2.5" />
                <circle
                  cx="22"
                  cy="22"
                  r="17"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="2.5"
                  strokeLinecap="round"
                  pathLength={100}
                  strokeDasharray={`${Math.max(2, download.percent)} 100`}
                  className="transition-[stroke-dasharray] duration-700"
                />
              </svg>
            )}
          </button>
        )}

        {children}

        {/* Discreet Frameless Window Controls */}
        <div className="pointer-events-auto h-11 flex items-center gap-0.5 pl-1">
          <button
            type="button"
            onClick={handleMinimize}
            title={pick("Minimiser", "Minimize", "Minimizar", "Minimieren")}
            aria-label={pick("Minimiser la fenêtre", "Minimize window", "Minimizar ventana", "Fenster minimieren")}
            className="w-9 h-9 rounded-xl flex items-center justify-center text-white/65 hover:text-white hover:bg-white/10 transition"
          >
            <Minus className="w-4 h-4" strokeWidth={1.85} />
          </button>
          <button
            type="button"
            onClick={onEnterBigScreen}
            title={pick("Mode plein écran", "Fullscreen mode", "Modo pantalla completa", "Vollbildmodus", "Tryb pełnoekranowy")}
            aria-label={pick("Mode plein écran", "Fullscreen mode", "Modo pantalla completa", "Vollbildmodus", "Tryb pełnoekranowy")}
            className="w-9 h-9 rounded-xl flex items-center justify-center text-white/65 hover:text-white hover:bg-white/10 transition"
          >
            <Maximize2 className="w-4 h-4" strokeWidth={1.85} />
          </button>
          <button
            type="button"
            onClick={handleClose}
            title={pick("Fermer", "Close", "Cerrar", "Schließen")}
            aria-label={pick("Fermer la fenêtre", "Close window", "Cerrar ventana", "Fenster schließen")}
            className="w-9 h-9 rounded-xl flex items-center justify-center text-white/65 hover:text-white hover:bg-white/15 transition"
          >
            <X className="w-3.5 h-3.5" strokeWidth={1.85} />
          </button>
        </div>
      </header>
    </>
  );
}
