import { useCallback, useEffect, useMemo, useState } from "react";
import { PALETTES, type PaletteId } from "./data/kuroData";
import type { ArticleId } from "./data/kuroBlog";
import type { TagId } from "./data/blogTags";
import {
  getArticleHref,
  getBlogHref,
  getHomeHref,
  getPageSeo,
  getTagHref,
  parseRoutePath,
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
import { DownloadHelp } from "./components/DownloadHelp";

type AppView =
  | { kind: "home"; locale: Locale }
  | { kind: "blog" }
  | { kind: "tag"; tag: TagId }
  | { kind: "article"; id: ArticleId; from: "home" | "blog" };

function routeToAppView(route: RouteView): AppView {
  if (route.kind === "article") {
    return { kind: "article", id: route.id, from: "blog" };
  }
  return route;
}

export default function App({ initialPath, messages = en }: { initialPath?: string; messages?: Messages }) {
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

  // Only the home page is translated; the blog is English
  const locale: Locale = view.kind === "home" ? view.locale : "en";
  const i18n = useMemo(() => ({ locale, t: messages }), [locale, messages]);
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
    const seo = getPageSeo(
      view.kind === "article" ? { kind: "article", id: view.id } : view,
      messages
    );
    document.title = seo.title;

    const metaDesc = document.querySelector('meta[name="description"]');
    if (metaDesc) metaDesc.setAttribute("content", seo.description);

    const canonical = document.querySelector('link[rel="canonical"]');
    if (canonical) canonical.setAttribute("href", seo.canonical);
  }, [view, messages]);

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
          isBlogActive={view.kind !== "home"}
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
