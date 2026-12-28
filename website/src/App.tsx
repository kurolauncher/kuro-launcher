import { useCallback, useEffect, useMemo, useState } from "react";
import { PALETTES, type PaletteId } from "./data/kuroData";
import type { ArticleId } from "./data/kuroBlog";
import type { TagId } from "./data/blogTags";
import {
  getArticleHref,
  getBlogHref,
  getHomeHref,
  getPageSeo,
  getPrivacyHref,
  getPrivacySeo,
  getTagHref,
  parseRoutePath,
  type PageSeo,
  type RouteView,
} from "./data/seo";
import { Navbar } from "./components/Navbar";
import { HeroSection } from "./components/HeroSection";
import { FeatureZigZag } from "./components/FeatureZigZag";
import { EcosystemGrid } from "./components/EcosystemGrid";
import { PillarsAndCta } from "./components/PillarsAndCta";
import { DownloadModal } from "./components/DownloadModal";
import { ImageLightbox, type LightboxImage } from "./components/ImageLightbox";
import { BlogPage } from "./components/BlogPage";
import { ArticlePage } from "./components/ArticlePage";
import { I18nContext, type Messages } from "./i18n";
import { en } from "./i18n/en";
import type { Locale } from "./i18n/locales";
import { FaqSection } from "./components/FaqSection";
import { PrivacyPage } from "./components/PrivacyPage";
import { LanguageLinks } from "./components/LanguageLinks";
import type { PrivacyText } from "./privacy";
import { DownloadHelp } from "./components/DownloadHelp";

type AppView =
  | { kind: "home"; locale: Locale }
  | { kind: "privacy"; locale: Locale }
  | { kind: "blog" }
  | { kind: "tag"; tag: TagId }
  | { kind: "article"; id: ArticleId; from: "home" | "blog" };

function applySeo(seo: PageSeo) {
  document.title = seo.title;
  document.querySelector('meta[name="description"]')?.setAttribute("content", seo.description);
  document.querySelector('link[rel="canonical"]')?.setAttribute("href", seo.canonical);
}

function routeToAppView(route: RouteView): AppView {
  if (route.kind === "article") {
    return { kind: "article", id: route.id, from: "blog" };
  }
  return route;
}

interface AppProps {
  initialPath?: string;
  messages?: Messages;
  /** Loaded only when the visit starts on the privacy page (its links are full page loads) */
  privacy?: PrivacyText;
}

export default function App({ initialPath, messages = en, privacy }: AppProps) {
  const [paletteId, setPaletteId] = useState<PaletteId>("sage");
  const [downloadOpen, setDownloadOpen] = useState(false);
  const [lightboxImage, setLightboxImage] = useState<LightboxImage | null>(null);
  const [view, setView] = useState<AppView>(() => {
    const path =
      initialPath ??
      (typeof window !== "undefined" ? window.location.pathname : "/");
    return routeToAppView(parseRoutePath(path));
  });

  const palette = PALETTES[paletteId];

  // The home and privacy pages are translated; the blog is English
  const locale: Locale = "locale" in view ? view.locale : "en";
  const onPrivacyPage = view.kind === "privacy";
  const i18n = useMemo(() => ({ locale, t: messages, onPrivacyPage }), [locale, messages, onPrivacyPage]);
  /** The blog is in English: from a translated home page, load it afresh instead of keeping that language's menus. */
  const leaveLocale = useCallback(
    (href: string) => {
      if (locale === "en") return false;
      window.location.assign(href);
      return true;
    },
    [locale]
  );

  // Sync document head metadata on client route transitions
  useEffect(() => {
    if (view.kind === "privacy") {
      if (privacy) applySeo(getPrivacySeo(view.locale, privacy));
      return;
    }
    const seo = getPageSeo(
      view.kind === "article" ? { kind: "article", id: view.id } : view,
      messages
    );
    applySeo(seo);
  }, [view, messages, privacy]);

  // Support browser back/forward navigation
  useEffect(() => {
    const onPopState = () => {
      setView(routeToAppView(parseRoutePath(window.location.pathname)));
    };
    window.addEventListener("popstate", onPopState);
    return () => window.removeEventListener("popstate", onPopState);
  }, []);

  const navigateToHome = useCallback((anchor?: string) => {
    const url = getHomeHref(anchor && anchor !== "#top" ? anchor : undefined, locale);
    if (typeof window !== "undefined") {
      window.history.pushState({}, "", url);
    }
    setView({ kind: "home", locale });
    if (!anchor || anchor === "#top") {
      window.setTimeout(() => {
        window.scrollTo({ top: 0, behavior: "smooth" });
      }, 20);
      return;
    }
    window.setTimeout(() => {
      const target = document.querySelector(anchor);
      if (target) target.scrollIntoView({ behavior: "smooth" });
    }, 40);
  }, [locale]);

  const navigateToBlog = useCallback(() => {
    if (leaveLocale(getBlogHref())) return;
    if (typeof window !== "undefined") {
      window.history.pushState({}, "", getBlogHref());
    }
    setView({ kind: "blog" });
  }, [leaveLocale]);

  const navigateToTag = useCallback((tag: TagId) => {
    if (typeof window !== "undefined") {
      window.history.pushState({}, "", getTagHref(tag));
    }
    setView({ kind: "tag", tag });
  }, []);

  const navigateToArticle = useCallback((id: ArticleId, from: "home" | "blog") => {
    if (leaveLocale(getArticleHref(id))) return;
    if (typeof window !== "undefined") {
      window.history.pushState({}, "", getArticleHref(id));
    }
    setView({ kind: "article", id, from });
  }, [leaveLocale]);

  const handleBackFromArticle = () => {
    if (view.kind === "article" && view.from === "blog") {
      navigateToBlog();
      return;
    }
    navigateToHome("#ecosystem");
  };

  return (
    <I18nContext.Provider value={i18n}>
      <div className="min-h-[100dvh] w-full bg-[#1f1f1f] text-[#f5f5f5] relative">
        <Navbar
          palette={palette}
          isBlogActive={view.kind !== "home" && view.kind !== "privacy"}
          onOpenDownload={() => setDownloadOpen(true)}
          onOpenBlog={navigateToBlog}
          onNavigateHome={navigateToHome}
        />

        {(view.kind === "blog" || view.kind === "tag") && (
          <BlogPage
            key={view.kind === "tag" ? view.tag : "all"}
            palette={palette}
            tag={view.kind === "tag" ? view.tag : undefined}
            onOpenBlog={navigateToBlog}
            onSelectTag={navigateToTag}
            onSelectArticle={(id) => navigateToArticle(id, "blog")}
          />
        )}

        {view.kind === "article" && (
          <ArticlePage
            articleId={view.id}
            from={view.from}
            palette={palette}
            onBack={handleBackFromArticle}
            onOpenBlog={navigateToBlog}
            onSelectTag={navigateToTag}
            onSelectArticle={(id) => navigateToArticle(id, view.from)}
          />
        )}

        {view.kind === "home" && (
          <main>
            <HeroSection
              palette={palette}
              onOpenDownload={() => setDownloadOpen(true)}
              onOpenLightbox={setLightboxImage}
            />

            <FeatureZigZag
              palette={palette}
              onOpenArticle={(id) => navigateToArticle(id, "home")}
              onOpenLightbox={setLightboxImage}
            />

            <EcosystemGrid
              palette={palette}
              onOpenArticle={(id) => navigateToArticle(id, "home")}
              onOpenBlog={navigateToBlog}
            />

            <FaqSection palette={palette} />

            <PillarsAndCta
              palette={palette}
              onSelectPalette={setPaletteId}
              onOpenDownload={() => setDownloadOpen(true)}
              onOpenBlog={navigateToBlog}
              onOpenArticle={(id) => navigateToArticle(id, "blog")}
              onNavigateHome={navigateToHome}
            />
          </main>
        )}

        {view.kind === "privacy" && privacy && <PrivacyPage text={privacy} palette={palette} />}

        {/* The home page has its own footer */}
        {view.kind !== "home" && (
          <footer className="w-full max-w-[1280px] mx-auto px-5 sm:px-10 lg:px-14 pb-12 flex flex-wrap items-center justify-between gap-x-6 gap-y-4 text-[14px] text-[#b4b4b4]">
            <a
              href={getPrivacyHref(locale)}
              aria-current={onPrivacyPage ? "page" : undefined}
              className="hover:text-white transition-colors"
            >
              {messages.footer.privacy}
            </a>
            {onPrivacyPage && (
              <LanguageLinks className="flex flex-wrap gap-x-6 gap-y-3" linkClassName="hover:text-white transition-colors" />
            )}
          </footer>
        )}

        <DownloadModal
          open={downloadOpen}
          onClose={() => setDownloadOpen(false)}
          palette={palette}
        />

        <DownloadHelp palette={palette} />

        <ImageLightbox
          image={lightboxImage}
          onClose={() => setLightboxImage(null)}
        />
      </div>
    </I18nContext.Provider>
  );
}
