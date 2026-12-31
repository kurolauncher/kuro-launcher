import { Maximize2 } from "lucide-react";
import type { PaletteConfig } from "../data/kuroData";
import type { ArticleId } from "../data/kuroBlog";
import { getArticleHref } from "../data/seo";
import type { LightboxImage } from "./ImageLightbox";
import { screenshotSrcSet } from "../data/images";
import { useI18n } from "../i18n";
import type { FeatureId } from "../i18n/en";

interface FeatureZigZagProps {
  palette: PaletteConfig;
  onOpenArticle: (id: ArticleId) => void;
  onOpenLightbox: (img: LightboxImage) => void;
}

interface FeatureItem {
  id: FeatureId;
  articleId: ArticleId;
  screenshot: string;
  reverse?: boolean;
  altMesh?: boolean;
}

const FEATURES: FeatureItem[] = [
  {
    id: "library",
    articleId: "steam",
    screenshot: `${import.meta.env.BASE_URL}screenshots/v2/kuro-library.webp`,
    reverse: false,
    altMesh: false,
  },
  {
    id: "boost",
    articleId: "boost",
    screenshot: `${import.meta.env.BASE_URL}screenshots/v2/kuro-boost.webp`,
    reverse: true,
    altMesh: true,
  },
  {
    id: "replay",
    articleId: "replay",
    screenshot: `${import.meta.env.BASE_URL}screenshots/v2/kuro-replay.webp`,
    reverse: false,
    altMesh: false,
  },
  {
    id: "stats",
    articleId: "wrapped",
    screenshot: `${import.meta.env.BASE_URL}screenshots/v2/kuro-wrapped.webp`,
    reverse: true,
    altMesh: true,
  },
  {
    id: "social",
    articleId: "social",
    screenshot: `${import.meta.env.BASE_URL}screenshots/v2/kuro-social.webp`,
    reverse: false,
    altMesh: false,
  },
];

export function FeatureZigZag({
  palette,
  onOpenArticle,
  onOpenLightbox,
}: FeatureZigZagProps) {
  const { t } = useI18n();
  return (
    <div className="py-4 sm:py-8">
      {FEATURES.map((feat) => {
        const mesh = feat.altMesh ? palette.studioMeshAlt : palette.studioMesh;
        const text = t.features[feat.id];
        return (
          <section key={feat.id} id={feat.id} className="py-14 lg:py-[64px]">
            <div className="u-shell grid grid-cols-1 md:grid-cols-2 items-center gap-9 lg:gap-[88px]">
              {/* Text column */}
              <div
                className={`max-w-[500px] ${
                  feat.reverse ? "order-1 md:order-2" : "order-1"
                }`}
              >
                <h2
                  data-reveal=""
                  className="font-semibold text-[34px] sm:text-[44px] lg:text-[52px] leading-[1.0] tracking-[-0.05em] text-[#f5f5f5]"
                  style={{ textWrap: "balance" }}
                >
                  {/* Visitors click these headings, so they lead to the guide like the CTA below */}
                  <a
                    href={getArticleHref(feat.articleId)}
                    onClick={(e) => {
                      if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
                      e.preventDefault();
                      onOpenArticle(feat.articleId);
                    }}
                    className="hover:text-white hover:underline decoration-white/25 underline-offset-[6px] transition-colors"
                  >
                    {text.title}
                  </a>
                </h2>

                {text.paragraphs.map((p, idx) => (
                  <p
                    key={idx}
                    data-reveal=""
                    className={`${
                      idx === 0 ? "mt-6" : "mt-3.5"
                    } text-[16px] leading-[1.64] tracking-[-0.012em] text-[#d8d8d8]`}
                  >
                    {p}
                  </p>
                ))}

                <div data-reveal="" className="mt-7">
                  <a
                    href={getArticleHref(feat.articleId)}
                    onClick={(e) => {
                      if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
                      e.preventDefault();
                      onOpenArticle(feat.articleId);
                    }}
                    className="kuro-lift inline-flex items-center justify-center min-h-[50px] px-6 rounded-full bg-[#383838] hover:bg-[#484848] text-[14px] font-semibold text-[#f5f5f5]"
                  >
                    {text.cta}
                  </a>
                </div>
              </div>

              {/* Real Kuro Screenshot inside Luminous Studio Frame */}
              <button
                type="button"
                data-reveal=""
                onClick={() =>
                  onOpenLightbox({
                    src: feat.screenshot,
                    alt: text.alt,
                    caption: text.caption,
                  })
                }
                className={`kuro-reveal-image group relative block w-full rounded-[22px] p-3.5 sm:p-5 overflow-hidden text-left cursor-zoom-in ${
                  feat.reverse ? "order-2 md:order-1" : "order-2"
                }`}
                style={{ background: mesh }}
              >
                <img
                  src={feat.screenshot}
                  srcSet={screenshotSrcSet(feat.screenshot)}
                  sizes="(min-width: 1280px) 600px, (min-width: 768px) 48vw, 92vw"
                  alt={text.alt}
                  width={1360}
                  height={820}
                  loading="lazy"
                  decoding="async"
                  className="w-full h-auto aspect-[1360/820] block rounded-[16px] shadow-[0_18px_48px_rgba(0,0,0,0.42)] transition-transform duration-700 ease-out group-hover:scale-[1.025]"
                />
                <span className="pointer-events-none absolute right-6 bottom-6 inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-black/75 backdrop-blur-md text-[11px] font-medium text-white opacity-0 group-hover:opacity-100 transition-opacity duration-300">
                  <Maximize2 className="w-3.5 h-3.5" />
                  <span>{t.hero.expand}</span>
                </span>
              </button>
            </div>
          </section>
        );
      })}
    </div>
  );
}
