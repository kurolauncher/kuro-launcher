import { useEffect, useState } from "react";
import { CheckCircle2, X } from "lucide-react";
import type { PaletteConfig } from "../data/kuroData";
import type { DownloadOs } from "../data/seo";
import { useI18n } from "../i18n";

interface DownloadHelpProps {
  palette: PaletteConfig;
}

/**
 * Shows install tips after any /download/<os> link is clicked, anywhere on the page.
 * The installers aren't code-signed yet, so Windows and macOS warn on first launch.
 */
export function DownloadHelp({ palette }: DownloadHelpProps) {
  const { t } = useI18n();
  const [os, setOs] = useState<DownloadOs | null>(null);

  useEffect(() => {
    const onClick = (e: MouseEvent) => {
      const link = (e.target as Element | null)?.closest?.('a[href*="/download/"]');
      if (!link) return;
      const target = link.getAttribute("href")?.split("/download/")[1] as DownloadOs | undefined;
      if (target === "windows" || target === "macos" || target === "linux") setOs(target);
    };
    document.addEventListener("click", onClick, true);
    return () => document.removeEventListener("click", onClick, true);
  }, []);

  const info = os ? t.help[os] : null;

  return (
    <>
      {info && (
        <aside
          role="status"
          aria-live="polite"
          className="kuro-pop fixed z-[90] left-4 right-4 bottom-4 sm:left-auto sm:right-6 sm:bottom-6 sm:w-[400px] rounded-[22px] bg-[#2e2e2e] p-5 shadow-[0_18px_48px_rgba(0,0,0,0.5)]"
        >
          <div className="flex items-start justify-between gap-4">
            <p className="flex items-center gap-2 text-[15px] font-semibold text-[#f5f5f5]">
              <CheckCircle2 className="w-5 h-5 shrink-0" style={{ color: palette.accentHex }} />
              {info.title}
            </p>
            <button
              type="button"
              onClick={() => setOs(null)}
              aria-label={t.help.close}
              className="w-7 h-7 shrink-0 rounded-full bg-[#3a3a3a] hover:bg-[#474747] flex items-center justify-center text-[#e4e4e4]"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
          <ol className="mt-4 space-y-2.5">
            {info.steps.map((step, i) => (
              <li key={i} className="grid grid-cols-[22px_minmax(0,1fr)] gap-2 text-[13.5px] leading-[1.5] text-[#d4d4d4]">
                <span className="font-mono text-[12px] font-semibold pt-[1px]" style={{ color: palette.accentHex }}>
                  {i + 1}.
                </span>
                <span>{step}</span>
              </li>
            ))}
          </ol>
        </aside>
      )}
    </>
  );
}
