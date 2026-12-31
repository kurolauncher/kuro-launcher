import { useLayoutEffect, useRef } from "react";
import { Clapperboard, Home, LibraryBig, Puzzle, Store, type Icon } from "./icons";
import type { ViewMode } from "../types";
import { useI18n } from "../lib/i18n";
import { BrandLogo } from "./BrandLogo";

const TAB_ICONS: Partial<Record<ViewMode, Icon>> = {
  hero: Home,
  library: LibraryBig,
  catalog: Store,
  captures: Clapperboard,
};

/** Centred, unless plugin tabs make it long enough to run under the buttons on
 *  the right: then it moves to the left just as much as needed. */
function useKeepClear(tabs: string) {
  const ref = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const nav = ref.current;
    const bar = document.querySelector<HTMLElement>("[data-topbar]");
    if (!nav || !bar) return;
    const fit = () => {
      const over = (window.innerWidth + nav.offsetWidth) / 2 + 12 - bar.offsetLeft;
      nav.style.marginLeft = over > 0 ? `${-2 * over}px` : "";
    };
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(nav);
    observer.observe(bar);
    window.addEventListener("resize", fit);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", fit);
    };
  }, [tabs]);
  return ref;
}

/** Top navigation shared by every page: icons in the middle of the window, with
 *  the name of the current page. Downloads, profile and settings are on the right
 *  (see TopBar and ProfileMenu). */
export function NavBar({
  activeView,
  onSelectView,
  onLogoTap,
  logoGlitch = false,
  pluginTabs = [],
}: {
  activeView: ViewMode;
  onSelectView: (view: ViewMode) => void;
  onLogoTap?: () => void;
  logoGlitch?: boolean;
  pluginTabs?: { view: ViewMode; label: string }[];
}) {
  const { pick } = useI18n();
  const items: { id: ViewMode; label: string }[] = [
    { id: "hero", label: pick("Accueil", "Home", "Inicio", "Start", "Start") },
    { id: "library", label: pick("Bibliothèque", "Library", "Biblioteca", "Bibliothek", "Biblioteka") },
    { id: "catalog", label: pick("Catalogue", "Store", "Catálogo", "Katalog", "Katalog") },
    // Always shown: saved clips stay viewable even when recording isn't available here
    { id: "captures", label: pick("Clips", "Clips", "Clips", "Clips", "Klipy") },
    ...pluginTabs.map((t) => ({ id: t.view, label: t.label })),
  ];

  const navRef = useKeepClear(items.map((i) => i.id).join("|"));

  return (
    <>
      <button
        type="button"
        onClick={() => {
          onLogoTap?.();
          onSelectView("hero");
        }}
        className={`fixed top-4 left-[4vw] z-40 w-11 h-11 rounded-2xl bg-zinc-900 hover:bg-zinc-800 flex items-center justify-center text-white shadow-[0_10px_30px_rgba(0,0,0,0.5)] transition-colors ${logoGlitch ? "logo-glitch" : ""}`}
        title="Kuro"
      >
        <BrandLogo className="w-6 h-6" />
      </button>
      <nav className="fixed top-4 inset-x-0 z-40 flex justify-center pointer-events-none">
        <div ref={navRef} className="pointer-events-auto h-11 flex items-center gap-1 rounded-2xl bg-zinc-900 p-1 shadow-[0_10px_30px_rgba(0,0,0,0.5)]">
          {items.map((item) => {
            const active = activeView === item.id;
            const TabIcon = TAB_ICONS[item.id] ?? Puzzle;
            return (
              <button
                key={item.id}
                type="button"
                role="tab"
                aria-selected={active}
                aria-label={item.label}
                title={active ? undefined : item.label}
                onClick={() => onSelectView(item.id)}
                className={`relative h-9 min-w-12 px-3.5 rounded-xl inline-flex items-center justify-center gap-2 text-sm font-semibold transition-colors ${
                  active ? "text-white" : "text-white/50 hover:text-white"
                }`}
              >
                {/* A plain fade: a pill sliding between tabs makes the browser measure
                    the whole page at the moment the next one is being built. */}
                <span
                  className={`absolute inset-0 rounded-xl bg-white/[0.14] transition-opacity duration-150 ${active ? "opacity-100" : "opacity-0"}`}
                />
                <TabIcon className="relative w-[19px] h-[19px]" />
                {active && <span className="relative max-w-[140px] truncate">{item.label}</span>}
              </button>
            );
          })}
        </div>
      </nav>
    </>
  );
}
