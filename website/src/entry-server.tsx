import { StrictMode } from "react";
import { renderToString } from "react-dom/server";
import App from "./App";
import { BLOG_ARTICLES } from "./data/kuroBlog";
import { BLOG_TAGS, getArticleTags, getArticlesForTag } from "./data/blogTags";
import { HOME_FAQ } from "./data/faq";
import { loadMessages } from "./i18n";
import { loadPrivacy } from "./privacy";
import { LOCALES } from "./i18n/locales";
import {
  BASE_PATH,
  SITE_NAME,
  SITE_ORIGIN,
  absoluteUrl,
  getHomeHref,
  getPageSeo,
  getPrivacyHref,
  getPrivacySeo,
  latestArticleDate,
  parseRoutePath,
  type PageSeo,
} from "./data/seo";

export interface PrerenderRoute {
  outFile: string;
  pathname: string;
  lastmod: string;
  priority: string;
  changefreq: "daily" | "weekly" | "monthly";
  seo: PageSeo;
  /** Shows the hero screenshot, worth preloading */
  hero?: boolean;
}

export async function render(pathname: string): Promise<string> {
  const route = parseRoutePath(pathname);
  const messages = await loadMessages("locale" in route ? route.locale : "en");
  const privacy = route.kind === "privacy" ? await loadPrivacy(route.locale) : undefined;
  return renderToString(
    <StrictMode>
      <App initialPath={pathname} messages={messages} privacy={privacy} />
    </StrictMode>
  );
}

export async function getPrerenderRoutes(): Promise<PrerenderRoute[]> {
  const latest = latestArticleDate();
  const routes: PrerenderRoute[] = [
    ...(await Promise.all(
      LOCALES.map(async (locale): Promise<PrerenderRoute> => ({
        outFile: locale === "en" ? "index.html" : `${locale}/index.html`,
        pathname: getHomeHref(undefined, locale),
        // The home page changes with every deploy (FAQ, features), not only with new articles
        lastmod: new Date().toISOString().slice(0, 10),
        priority: locale === "en" ? "1.0" : "0.9",
        changefreq: "weekly",
        seo: getPageSeo({ kind: "home", locale }, await loadMessages(locale)),
        hero: true,
      }))
    )),
    ...(await Promise.all(
      LOCALES.map(async (locale): Promise<PrerenderRoute> => ({
        outFile: `${locale === "en" ? "" : `${locale}/`}privacy/index.html`,
        pathname: getPrivacyHref(locale),
        // Same day as "Last updated" in src/privacy/
        lastmod: "2026-12-28",
        priority: "0.3",
        changefreq: "monthly",
        seo: getPrivacySeo(locale, await loadPrivacy(locale)),
      }))
    )),
    {
      outFile: "blog/index.html",
      pathname: `${BASE_PATH}blog/`,
      lastmod: latest,
      priority: "0.8",
      changefreq: "weekly",
      seo: getPageSeo({ kind: "blog" }),
    },
  ];

  for (const article of BLOG_ARTICLES) {
    routes.push({
      outFile: `blog/${article.id}/index.html`,
      pathname: `${BASE_PATH}blog/${article.id}/`,
      lastmod: article.dateIso,
      priority: "0.7",
      changefreq: "monthly",
      seo: getPageSeo({ kind: "article", id: article.id }),
    });
  }

  for (const tag of BLOG_TAGS) {
    const dates = getArticlesForTag(tag.id)
      .map((id) => BLOG_ARTICLES.find((a) => a.id === id)?.dateIso ?? latest)
      .sort();
    routes.push({
      outFile: `blog/tag/${tag.id}/index.html`,
      pathname: `${BASE_PATH}blog/tag/${tag.id}/`,
      lastmod: dates[dates.length - 1] ?? latest,
      priority: "0.5",
      changefreq: "weekly",
      seo: getPageSeo({ kind: "tag", tag: tag.id }),
    });
  }

  return routes;
}

/** Data for the RSS feed and llms.txt, generated next to the pages. */
export function getFeedData() {
  return {
    siteName: SITE_NAME,
    origin: SITE_ORIGIN,
    home: absoluteUrl(),
    blog: absoluteUrl("blog/"),
    articles: [...BLOG_ARTICLES]
      .sort((a, b) => b.dateIso.localeCompare(a.dateIso))
      .map((a) => ({
        title: a.title,
        url: absoluteUrl(`blog/${a.id}/`),
        dateIso: a.dateIso,
        summary: a.summary,
        tags: getArticleTags(a.id).map((t) => t.label),
      })),
    tags: BLOG_TAGS.map((t) => ({
      label: t.label,
      url: absoluteUrl(`blog/tag/${t.id}/`),
      description: t.description,
    })),
    faq: HOME_FAQ,
  };
}

export const SITEMAP_ORIGIN = SITE_ORIGIN;
export { OG_LOCALES } from "./i18n/locales";
