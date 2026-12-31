import { Download } from "lucide-react";
import type { PaletteConfig } from "../data/kuroData";
import { usePlatform } from "../data/platform";
import { getDownloadHref } from "../data/seo";
import { SendToPcButton } from "./SendToPcButton";

const OS_LABEL = { windows: "Windows", macos: "macOS", linux: "Linux" } as const;

/** Download box at the end of every article. */
export function ArticleCta({ palette }: { palette: PaletteConfig }) {
  const platform = usePlatform();
  const buttonClass =
    "kuro-press inline-flex items-center justify-center gap-2.5 min-h-[52px] px-6 rounded-full text-[15px] font-semibold whitespace-nowrap hover:opacity-90";

  return (
    <aside
      data-reveal=""
      aria-labelledby="article-cta-heading"
      className="mt-14 rounded-[24px] bg-[#2a2a2a] p-6 sm:p-8 flex flex-col sm:flex-row sm:items-center justify-between gap-6"
    >
      <div>
        <h2 id="article-cta-heading" className="text-[22px] font-semibold tracking-[-0.03em] text-[#f5f5f5]">
          Try Kuro, it's free
        </h2>
        <p className="mt-2 text-[15px] leading-[1.55] text-[#c8c8c8]">
          Every PC game in one library, with auto-clips and instant replay. No account needed.
        </p>
      </div>
      <div
        className="shrink-0 rounded-full self-start sm:self-auto"
        style={{ backgroundColor: palette.primaryHex, color: palette.primaryTextHex }}
      >
        {platform === "mobile" ? (
          <SendToPcButton className={buttonClass} />
        ) : (
          <a href={getDownloadHref(platform)} className={buttonClass}>
            <Download className="w-[18px] h-[18px]" />
            <span>Download for {OS_LABEL[platform]}</span>
          </a>
        )}
      </div>
    </aside>
  );
}
