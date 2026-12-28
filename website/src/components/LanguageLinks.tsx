import { useEffect, useRef } from "react";
import { Globe } from "lucide-react";
import { getHomeHref } from "../data/seo";
import { useI18n } from "../i18n";
import { LOCALES, LOCALE_NAMES } from "../i18n/locales";

/** Plain links to the home page in each language: crawlable, and they work without JavaScript. */
export function LanguageLinks({ className, linkClassName }: { className: string; linkClassName: string }) {
  const { locale, t } = useI18n();
  return (
    <nav aria-label={t.footer.languages} className={className}>
      {LOCALES.map((l) => (
        <a
          key={l}
          href={getHomeHref(undefined, l)}
          hrefLang={l}
          lang={l}
          aria-current={l === locale ? "true" : undefined}
          className={`${linkClassName} ${l === locale ? "text-white font-semibold" : ""}`}
        >
          {LOCALE_NAMES[l]}
        </a>
      ))}
    </nav>
  );
}

/** Navbar dropdown, closed by a click elsewhere or Escape. */
export function LanguageMenu() {
  const { locale, t } = useI18n();
  const ref = useRef<HTMLDetailsElement | null>(null);

  useEffect(() => {
    const close = () => ref.current?.removeAttribute("open");
    const onPointer = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) close();
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") close();
    };
    document.addEventListener("mousedown", onPointer);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onPointer);
      document.removeEventListener("keydown", onKey);
    };
  }, []);

  return (
    <details ref={ref} className="relative hidden sm:block">
      <summary
        aria-label={`${t.nav.language}: ${LOCALE_NAMES[locale]}`}
        className="flex cursor-pointer list-none items-center gap-1.5 h-[38px] px-2.5 rounded-full text-[13px] font-semibold uppercase text-[#f5f5f5] hover:bg-white/10 transition-colors [&::-webkit-details-marker]:hidden"
      >
        <Globe aria-hidden="true" className="w-4 h-4" />
        {locale}
      </summary>
      <LanguageLinks
        className="absolute right-0 top-[calc(100%+14px)] w-[150px] grid gap-0.5 rounded-[18px] bg-[#2c2c2c] p-2 shadow-[0_18px_44px_rgba(0,0,0,0.5)]"
        linkClassName="px-3 py-2 rounded-[12px] text-[14px] text-[#d4d4d4] hover:bg-[#3a3a3a]"
      />
    </details>
  );
}
