import { Clapperboard, Download, Home, LibraryBig, Store, type Icon } from "../icons";
import type { ViewMode } from "../../types";
import { useI18n } from "../../lib/i18n";
import { BrandLogo } from "../BrandLogo";

interface LeftDockProps {
  activeView: ViewMode;
  onSelectView: (view: ViewMode) => void;
  /** Downloads in progress, shown as a badge. */
  activeDownloads?: number;
}

/** The classic design's navigation: the same pages and icons as the modern one,
 *  on the left. Settings and stats are in the profile menu, top right. */
export function ClassicLeftDock({ activeView, onSelectView, activeDownloads = 0 }: LeftDockProps) {
  const { pick } = useI18n();
  const pages: { id: ViewMode; label: string; icon: Icon }[] = [
    { id: "hero", label: pick("Accueil", "Home", "Inicio", "Start", "Start"), icon: Home },
    { id: "library", label: pick("Bibliothèque", "Library", "Biblioteca", "Bibliothek", "Biblioteka"), icon: LibraryBig },
    { id: "catalog", label: pick("Catalogue", "Store", "Catálogo", "Katalog", "Katalog"), icon: Store },
    { id: "captures", label: pick("Clips", "Clips", "Clips", "Clips", "Klipy"), icon: Clapperboard },
  ];

  const button = (id: ViewMode, label: string, PageIcon: Icon, badge = 0) => {
    const active = activeView === id;
    return (
      <button
        key={id}
        type="button"
        onClick={() => onSelectView(id)}
        aria-label={label}
        aria-current={active ? "page" : undefined}
        className={`group relative w-10 h-10 rounded-xl flex items-center justify-center transition-colors duration-150 ${
          active ? "bg-white/[0.14] text-white" : "text-white/50 hover:text-white"
        }`}
      >
        <PageIcon className="w-[20px] h-[20px]" />
        {badge > 0 && (
          <span className="absolute -top-0.5 -right-0.5 min-w-[16px] h-4 px-1 rounded-full bg-white text-[10px] font-bold leading-4 text-zinc-950 text-center tabular-nums">
            {badge}
          </span>
        )}
        <span className="pointer-events-none opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100 transition-opacity duration-150 absolute left-[54px] whitespace-nowrap px-3 py-1.5 rounded-xl bg-zinc-800 text-xs font-semibold text-white shadow-2xl">
          {label}
        </span>
      </button>
    );
  };

  return (
    <div className="fixed left-5 top-4 bottom-4 z-40 w-[52px] flex flex-col items-center pointer-events-none">
      <button
        type="button"
        onClick={() => onSelectView("hero")}
        title="Kuro"
        className="pointer-events-auto w-11 h-11 rounded-2xl bg-zinc-900 hover:bg-zinc-800 flex items-center justify-center text-white shadow-[0_10px_30px_rgba(0,0,0,0.5)] transition-colors"
      >
        <BrandLogo className="w-6 h-6" />
      </button>

      <nav
        aria-label={pick("Navigation principale", "Main navigation", "Navegación principal", "Hauptnavigation", "Nawigacja główna")}
        className="pointer-events-auto my-auto p-1.5 rounded-2xl bg-zinc-900 shadow-[0_10px_30px_rgba(0,0,0,0.5)] flex flex-col items-center gap-1"
      >
        {pages.map((p) => button(p.id, p.label, p.icon))}
        <div className="w-6 h-px bg-white/10 my-1" />
        {button("downloads", pick("Téléchargements", "Downloads", "Descargas", "Downloads", "Pobieranie"), Download, activeDownloads)}
      </nav>

      {/* As tall as the logo, so the navigation stays in the middle. */}
      <div className="h-11" aria-hidden="true" />
    </div>
  );
}
