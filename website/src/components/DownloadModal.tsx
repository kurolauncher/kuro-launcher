import { useEffect } from "react";
import { Cpu, Download, ShieldCheck, Terminal, X } from "lucide-react";
import { KURO_LINKS, type PaletteConfig } from "../data/kuroData";
import { getDownloadHref } from "../data/seo";
import { useI18n } from "../i18n";
import { SendToPcButton } from "./SendToPcButton";
import { AppleIcon, BrandLogo, DiscordIcon, GitHubIcon, WindowsIcon } from "./BrandIcons";

interface DownloadModalProps {
  open: boolean;
  onClose: () => void;
  palette: PaletteConfig;
}

export function DownloadModal({ open, onClose, palette }: DownloadModalProps) {
  const { locale, t } = useI18n();
  const megabytes = (n: number) => `${n.toLocaleString(locale)} ${locale === "fr" ? "Mo" : "MB"}`;
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onClose]);

  return (
    <>
      {open && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center p-4"
          role="dialog"
          aria-modal="true"
          aria-labelledby="kuro-download-title"
        >
          <div
            onClick={onClose}
            className="kuro-fade fixed inset-0 bg-black/70 backdrop-blur-md"
          />

          <div
            className="kuro-pop relative z-10 w-full max-w-xl max-h-[calc(100dvh-32px)] overflow-y-auto rounded-[28px] bg-[#2a2a2a] p-6 sm:p-7 shadow-[0_32px_90px_rgba(0,0,0,0.65)]"
          >
            <div className="flex items-start justify-between gap-4">
              <div className="flex items-center gap-3">
                <span className="w-10 h-10 rounded-2xl bg-[#1a1a1a] flex items-center justify-center text-white">
                  <BrandLogo className="w-5 h-5" />
                </span>
                <div>
                  <h3
                    id="kuro-download-title"
                    className="font-semibold text-xl tracking-tight text-[#f5f5f5]"
                  >
                    {t.modal.title}
                  </h3>
                  <p className="text-xs text-[#b4b4b4]">
                    {t.modal.subtitle}
                  </p>
                </div>
              </div>

              <button
                type="button"
                onClick={onClose}
                aria-label={t.modal.close}
                className="w-8 h-8 rounded-full bg-[#383838] hover:bg-[#484848] flex items-center justify-center text-zinc-200 transition-colors"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <p className="sm:hidden mt-4 rounded-[14px] bg-[#2a2a2a] px-4 py-3 text-[13px] leading-relaxed text-[#d4d4d4]">
              {t.modal.phoneBefore}{" "}
              <strong className="text-white">kurolauncher.xyz</strong> {t.modal.phoneAfter}
            </p>
            <SendToPcButton className="sm:hidden kuro-press mt-2 w-full inline-flex items-center justify-center gap-2.5 min-h-[48px] rounded-full bg-[#f5f5f5] text-[#171717] text-[15px] font-semibold" />

            {/* Installers download straight from the latest GitHub release */}
            <div className="mt-6 grid grid-cols-1 sm:grid-cols-3 gap-3">
              <a
                href={getDownloadHref("windows")}
                className="kuro-press block text-left rounded-[20px] p-4"
                style={{
                  backgroundColor: palette.primaryHex,
                  color: palette.primaryTextHex,
                }}
              >
                <div className="flex items-center justify-between">
                  <span className="inline-flex items-center gap-1.5 text-xs font-mono font-semibold uppercase">
                    <WindowsIcon className="w-3.5 h-3.5" />
                    {t.modal.installer}
                  </span>
                  <Download className="w-4 h-4" />
                </div>
                <p className="mt-2 font-semibold text-base">
                  {t.modal.windows}
                </p>
                <p className="mt-0.5 text-xs opacity-85 font-mono">
                  Windows 10/11 x64
                </p>
              </a>

              <a
                href={getDownloadHref("macos")}
                className="kuro-press block text-left rounded-[20px] p-4 bg-[#363636] hover:bg-[#424242] text-white"
              >
                <div className="flex items-center justify-between text-zinc-300">
                  <span className="inline-flex items-center gap-1.5 text-xs font-mono font-semibold uppercase">
                    <AppleIcon className="w-3.5 h-3.5" />
                    .DMG Universal
                  </span>
                  <Download className="w-4 h-4" />
                </div>
                <p className="mt-2 font-semibold text-base">
                  {t.modal.mac}
                </p>
                <p className="mt-0.5 text-xs text-[#b4b4b4] font-mono">
                  Apple Silicon &amp; Intel
                </p>
              </a>

              <a
                href={getDownloadHref("linux")}
                className="kuro-press block text-left rounded-[20px] p-4 bg-[#363636] hover:bg-[#424242] text-white"
              >
                <div className="flex items-center justify-between text-zinc-300">
                  <span className="inline-flex items-center gap-1.5 text-xs font-mono font-semibold uppercase">
                    <Terminal className="w-3.5 h-3.5" />
                    AppImage · deb · rpm
                  </span>
                  <Download className="w-4 h-4" />
                </div>
                <p className="mt-2 font-semibold text-base">
                  {t.modal.linux}
                </p>
                <p className="mt-0.5 text-xs text-[#b4b4b4] font-mono">
                  x86_64
                </p>
              </a>
            </div>

            {/* RAM footprint comparison */}
            <div className="mt-5 rounded-[20px] bg-[#1f1f1f] p-4 space-y-3">
              <div className="flex items-center justify-between text-xs">
                <span className="font-medium text-zinc-200 flex items-center gap-1.5">
                  <Cpu className="w-3.5 h-3.5" style={{ color: palette.accentHex }} />
                  {t.modal.ramTitle}
                </span>
                <span className="font-mono text-[#b4b4b4]">
                  {t.modal.ramNote}
                </span>
              </div>

              <div className="space-y-2.5">
                <div>
                  <div className="flex justify-between text-[11px] font-mono mb-1">
                    <span className="text-white font-semibold">
                      Kuro (Tauri v2 · Rust)
                    </span>
                    <span style={{ color: palette.accentHex }}>{megabytes(44.8)} RAM</span>
                  </div>
                  <div className="h-2 rounded-full bg-white/[0.08] overflow-hidden">
                    <div
                      className="h-full rounded-full w-[11%]"
                      style={{ backgroundColor: palette.accentHex }}
                    />
                  </div>
                </div>

                <div>
                  <div className="flex justify-between text-[11px] font-mono mb-1 text-[#9e9e9e]">
                    <span>{t.modal.ramOthers}</span>
                    <span>{megabytes(480)} RAM</span>
                  </div>
                  <div className="h-2 rounded-full bg-white/[0.08] overflow-hidden">
                    <div className="h-full rounded-full w-[88%] bg-zinc-600" />
                  </div>
                </div>
              </div>
            </div>

            <div className="mt-5 flex flex-wrap items-center justify-between gap-3 text-[11px] text-[#b4b4b4]">
              <span className="inline-flex items-center gap-1.5">
                <ShieldCheck className="w-3.5 h-3.5 text-zinc-300" />
                {t.modal.footer}
              </span>
              <div className="flex items-center gap-3">
                <a
                  href={KURO_LINKS.github}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="inline-flex items-center gap-1.5 text-zinc-200 hover:text-white transition-colors"
                >
                  <GitHubIcon className="w-3.5 h-3.5" />
                  <span>GitHub</span>
                </a>
                <a
                  href={KURO_LINKS.discord}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="inline-flex items-center gap-1.5 text-zinc-200 hover:text-white transition-colors"
                >
                  <DiscordIcon className="w-3.5 h-3.5" />
                  <span>Discord</span>
                </a>
              </div>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
