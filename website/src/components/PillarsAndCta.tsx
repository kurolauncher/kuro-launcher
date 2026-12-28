import { KURO_LINKS, PALETTES, type PaletteConfig, type PaletteId } from "../data/kuroData";
import type { ArticleId } from "../data/kuroBlog";
import { getArticleHref, getBlogHref, getPrivacyHref, getTagHref } from "../data/seo";
import { useI18n } from "../i18n";
import { LanguageLinks } from "./LanguageLinks";
import { Heart } from "lucide-react";
import { DiscordIcon, GitHubIcon, WindowsIcon } from "./BrandIcons";

interface PillarsAndCtaProps {
  palette: PaletteConfig;
  onSelectPalette: (id: PaletteId) => void;
  onOpenDownload: () => void;
  onOpenBlog: () => void;
  onOpenArticle: (id: ArticleId) => void;
  onNavigateHome: (anchor?: string) => void;
}

export function PillarsAndCta({
  palette,
  onSelectPalette,
  onOpenDownload,
  onOpenBlog,
  onOpenArticle,
  onNavigateHome,
}: PillarsAndCtaProps) {
  const { locale, t, homeHref } = useI18n();
  return (
    <>
      {/* Principles Section */}
      <section className="py-20 sm:py-28 lg:py-[132px]">
        <div className="u-shell grid grid-cols-1 lg:grid-cols-[minmax(0,1fr)_minmax(420px,0.88fr)] items-start gap-12 lg:gap-[116px]">
          <div className="max-w-[640px]">
            <span
              className="inline-flex items-center rounded-full bg-[#2a2a2a] px-3 py-1.5 text-[12px] font-semibold mb-7"
              style={{ color: palette.accentHex }}
            >
              Kuro Desktop
            </span>
            <h2
              className="font-semibold text-[38px] sm:text-[50px] lg:text-[62px] leading-[1.02] tracking-[-0.058em] text-[#f5f5f5]"
              style={{ textWrap: "balance" }}
            >
              {t.pillars.heading}
            </h2>
            <p className="mt-7 max-w-[600px] text-[17px] sm:text-[18px] leading-[1.62] text-[#d4d4d4]">
              {t.pillars.text}
            </p>
          </div>

          <div className="lg:pt-[42px] space-y-10 sm:space-y-[50px]">
            {t.pillars.items.map((title, i) => (
              <div
                key={title}
                className="grid grid-cols-[44px_minmax(0,1fr)] gap-5 sm:gap-6 items-start"
              >
                <span
                  className="text-[12px] font-semibold pt-1.5 font-mono"
                  style={{ color: palette.accentHex }}
                >
                  {`0${i + 1}`}
                </span>
                <h3
                  className="font-semibold text-[24px] sm:text-[30px] lg:text-[34px] leading-[1.08] tracking-[-0.04em] text-[#f5f5f5]"
                  style={{ textWrap: "balance" }}
                >
                  {title}
                </h3>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Bottom Rounded CTA Banner */}
      <section className="pb-10">
        <div className="u-shell">
          <div className="rounded-[30px] sm:rounded-[42px] bg-[#333333] min-h-[420px] sm:min-h-[480px] lg:min-h-[520px] px-6 py-16 lg:p-[86px] flex flex-col items-center justify-center gap-8 text-center shadow-[0_16px_48px_rgba(0,0,0,0.22)]">
            <div>
              <span
                className="inline-flex items-center rounded-full bg-[#262626] px-3 py-1.5 text-[12px] font-semibold mb-7"
                style={{ color: palette.accentHex }}
              >
                {t.cta.badge}
              </span>
              <h2
                className="max-w-[900px] font-semibold text-[40px] sm:text-[58px] lg:text-[72px] leading-[0.98] tracking-[-0.06em] text-[#f5f5f5]"
                style={{ textWrap: "balance" }}
              >
                {t.cta.heading}
              </h2>
            </div>

            <div className="flex flex-wrap items-center justify-center gap-3">
              <button
                type="button"
                onClick={onOpenDownload}
                className="kuro-press inline-flex items-center justify-center gap-2 min-h-[52px] px-6 rounded-full text-[14px] font-semibold"
                style={{
                  backgroundColor: palette.primaryHex,
                  color: palette.primaryTextHex,
                }}
              >
                <WindowsIcon className="w-4 h-4" />
                <span>{t.nav.download}</span>
              </button>

              <a
                href="#library"
                className="kuro-press inline-flex items-center justify-center min-h-[52px] px-6 rounded-full text-[14px] font-semibold bg-[#424242] hover:bg-[#505050] text-[#f5f5f5]"
              >
                {t.hero.explore}
              </a>
            </div>
          </div>
        </div>
      </section>

      {/* 4-Column Footer */}
      <footer className="pt-20 sm:pt-28 pb-12 bg-[#1f1f1f]">
        <div className="u-shell">
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-[minmax(240px,1.35fr)_repeat(3,minmax(0,1fr))] items-start gap-12 lg:gap-[64px]">
            {/* Intro + Palette switcher */}
            <div className="sm:col-span-2 lg:col-span-1 space-y-5">
              <a
                href={homeHref()}
                onClick={(e) => {
                  if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
                  e.preventDefault();
                  onNavigateHome("#top");
                }}
                className="inline-flex items-center gap-2.5 text-[20px] font-semibold tracking-[-0.035em] text-[#f5f5f5] hover:opacity-75 transition-opacity"
              >
                <img
                  src={`${import.meta.env.BASE_URL}kuro-logo-96.webp`}
                  alt="Kuro logo"
                  width={36}
                  height={36}
                  className="w-9 h-9 rounded-full object-cover"
                />
                <span>kuro</span>
              </a>

              <div>
                <p className="text-[12px] text-[#9e9e9e] mb-2">
                  {t.footer.palette}
                </p>
                <div
                  role="radiogroup"
                  aria-label={t.footer.palette}
                  className="inline-flex items-center gap-1 rounded-full bg-[#2a2a2a] p-1"
                >
                  {(Object.keys(PALETTES) as PaletteId[]).map((id) => {
                    const p = PALETTES[id];
                    const active = palette.id === id;
                    return (
                      <button
                        key={id}
                        type="button"
                        role="radio"
                        aria-checked={active}
                        onClick={() => onSelectPalette(id)}
                        className={`inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-medium transition-colors ${
                          active
                            ? "bg-[#3d3d3d] text-white font-semibold"
                            : "text-[#a6a6a6] hover:text-white"
                        }`}
                      >
                        <span
                          className="w-2.5 h-2.5 rounded-full"
                          style={{ backgroundColor: p.swatch }}
                        />
                        <span>{p.label}</span>
                      </button>
                    );
                  })}
                </div>
              </div>
            </div>

            {/* Column 2: Product */}
            <div>
              <p className="text-[15px] font-semibold tracking-[-0.02em] text-[#f5f5f5] mb-6">
                {t.footer.product}
              </p>
              <nav aria-label={t.footer.productLinks} className="grid grid-cols-1 gap-3.5 text-[15px] text-[#d4d4d4]">
                <a href={homeHref()} className="w-fit hover:opacity-55 transition-opacity">
                  Kuro Desktop
                </a>
                <a
                  href={homeHref("#library")}
                  className="w-fit hover:opacity-55 transition-opacity"
                >
                  {t.footer.library}
                </a>
                <a href={homeHref("#boost")} className="w-fit hover:opacity-55 transition-opacity">
                  Kuro Boost
                </a>
                <button
                  type="button"
                  onClick={onOpenDownload}
                  className="w-fit text-left hover:opacity-55 transition-opacity"
                >
                  {t.nav.download}
                </button>
              </nav>
            </div>

            {/* Column 3: Blog */}
            <div>
              <p className="text-[15px] font-semibold tracking-[-0.02em] text-[#f5f5f5] mb-6">
                Blog
              </p>
              <nav aria-label={t.footer.blogLinks} className="grid grid-cols-1 gap-3.5 text-[15px] text-[#d4d4d4]">
                <a
                  href={getBlogHref()}
                  onClick={(e) => {
                    if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
                    e.preventDefault();
                    onOpenBlog();
                  }}
                  className="w-fit text-left hover:opacity-55 transition-opacity"
                >
                  {t.footer.allArticles}
                </a>
                <a
                  href={getArticleHref("replay")}
                  onClick={(e) => {
                    if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
                    e.preventDefault();
                    onOpenArticle("replay");
                  }}
                  className="w-fit text-left hover:opacity-55 transition-opacity"
                >
                  {t.footer.replay}
                </a>
                <a
                  href={getArticleHref("wrapped")}
                  onClick={(e) => {
                    if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
                    e.preventDefault();
                    onOpenArticle("wrapped");
                  }}
                  className="w-fit text-left hover:opacity-55 transition-opacity"
                >
                  {t.footer.wrapped}
                </a>
                <a
                  href={getArticleHref("boost")}
                  onClick={(e) => {
                    if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
                    e.preventDefault();
                    onOpenArticle("boost");
                  }}
                  className="w-fit text-left hover:opacity-55 transition-opacity"
                >
                  Kuro Boost
                </a>
                <a
                  href={getArticleHref("all-games-one-launcher")}
                  onClick={(e) => {
                    if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
                    e.preventDefault();
                    onOpenArticle("all-games-one-launcher");
                  }}
                  className="w-fit text-left hover:opacity-55 transition-opacity"
                >
                  {t.footer.allGames}
                </a>
                <a href={getTagHref("guides")} className="w-fit hover:opacity-55 transition-opacity">
                  {t.footer.guides}
                </a>
              </nav>
            </div>

            {/* Column 4: Community */}
            <div>
              <p className="text-[15px] font-semibold tracking-[-0.02em] text-[#f5f5f5] mb-6">
                {t.footer.community}
              </p>
              <nav aria-label={t.footer.communityLinks} className="grid grid-cols-1 gap-3.5 text-[15px] text-[#d4d4d4]">
                <a
                  href={KURO_LINKS.discord}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="w-fit inline-flex items-center gap-2.5 hover:opacity-55 transition-opacity"
                >
                  <DiscordIcon className="w-4 h-4 text-[#9e9e9e]" />
                  <span>{t.footer.joinDiscord}</span>
                </a>
                <a
                  href={KURO_LINKS.kofi}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="w-fit inline-flex items-center gap-2.5 hover:opacity-55 transition-opacity"
                >
                  <Heart className="w-4 h-4 text-[#9e9e9e]" />
                  <span>{t.footer.kofi}</span>
                </a>
                <a
                  href={KURO_LINKS.github}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="w-fit inline-flex items-center gap-2.5 hover:opacity-55 transition-opacity"
                >
                  <GitHubIcon className="w-4 h-4 text-[#9e9e9e]" />
                  <span>{t.footer.github}</span>
                </a>
                <a
                  href={KURO_LINKS.release}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="w-fit hover:opacity-55 transition-opacity"
                >
                  {t.footer.release}
                </a>
                <a
                  href={getArticleHref("tauri-rust")}
                  onClick={(e) => {
                    if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
                    e.preventDefault();
                    onOpenArticle("tauri-rust");
                  }}
                  className="w-fit text-left hover:opacity-55 transition-opacity"
                >
                  Tauri v2 &amp; Rust
                </a>
              </nav>
            </div>
          </div>

          <LanguageLinks
            className="mt-16 sm:mt-24 flex flex-wrap gap-x-6 gap-y-3 text-[14px] text-[#b4b4b4]"
            linkClassName="hover:text-white transition-colors"
          />

          <div className="mt-8 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4 text-[13px] text-[#8e8e8e]">
            <span>© 2026 Kuro · PolyForm Noncommercial 1.0.0</span>
            <a href={getPrivacyHref(locale)} className="text-[#b4b4b4] hover:text-white transition-colors">
              {t.footer.privacy}
            </a>
            <span>Tauri v2 (Rust) · React · TypeScript · Tailwind · Framer Motion</span>
          </div>
        </div>
      </footer>
    </>
  );
}
