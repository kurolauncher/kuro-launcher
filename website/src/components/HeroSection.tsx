import { useEffect, useRef, useState } from "react";
import {
  ChevronDown,
  Cpu,
  Download,
  Maximize2,
  Sparkles,
  Terminal,
} from "lucide-react";
import type { PaletteConfig } from "../data/kuroData";
import { usePlatform } from "../data/platform";
import { getArticleHref, getDownloadHref } from "../data/seo";
import { AppleIcon, WindowsIcon } from "./BrandIcons";
import type { LightboxImage } from "./ImageLightbox";
import { screenshotSrcSet } from "../data/images";
import { LiveStatsBar } from "./LiveStatsBar";
import { SendToPcButton } from "./SendToPcButton";

interface HeroSectionProps {
  palette: PaletteConfig;
  onOpenDownload: () => void;
  onOpenLightbox: (img: LightboxImage) => void;
}

export function HeroSection({
  palette,
  onOpenDownload,
  onOpenLightbox,
}: HeroSectionProps) {
  const [dropdownOpen, setDropdownOpen] = useState(false);
  const dropdownRef = useRef<HTMLDivElement | null>(null);
  const platform = usePlatform();

  const PlatformIcon =
    platform === "macos" ? AppleIcon : platform === "linux" ? Terminal : WindowsIcon;
  const platformLabel =
    platform === "macos" ? "Download for macOS" : platform === "linux" ? "Download for Linux" : "Download Kuro";

  useEffect(() => {
    const onOutside = (e: MouseEvent) => {
      if (dropdownRef.current && !dropdownRef.current.contains(e.target as Node)) {
        setDropdownOpen(false);
      }
    };
    document.addEventListener("mousedown", onOutside);
    return () => document.removeEventListener("mousedown", onOutside);
  }, []);

  return (
    <section id="top" className="relative pt-14 sm:pt-20 pb-12 sm:pb-16">
      <div className="u-shell">
        <div className="max-w-[980px] mx-auto text-center">
          {/* Announcement pill */}
          <a
            href={getArticleHref("fortnite-auto-clip")}
            className="kuro-rise inline-flex items-center gap-2 rounded-full bg-[#333333] hover:bg-[#3d3d3d] px-[10px] py-[6px] text-[14px] font-medium text-[#f5f5f5] transition-colors mb-7"
          >
            <span
              className="px-2 py-1 rounded-full text-[11px] font-semibold leading-none tracking-[0.02em]"
              style={{
                backgroundColor: palette.primaryHex,
                color: palette.primaryTextHex,
              }}
            >
              New
            </span>
            <span className="inline-flex items-center gap-1.5 pr-1">
              <Sparkles className="w-3.5 h-3.5" style={{ color: palette.accentHex }} />
              <span>Auto-clip your Fortnite wins</span>
            </span>
          </a>

          {/* Display H1 */}
          <h1
            className="kuro-rise font-semibold text-[#f5f5f5] text-[48px] sm:text-[68px] lg:text-[92px] leading-[0.96] tracking-[-0.052em]"
            style={{ textWrap: "balance" }}
          >
            Meet Kuro Launcher
          </h1>

          {/* 2-line subtitle */}
          <p
            className="kuro-rise mt-7 max-w-[620px] mx-auto text-[18px] sm:text-[21px] leading-[1.55] tracking-[-0.02em] text-[#e4e4e4]"
          >
            The free all-in-one PC game launcher, with auto-clips.
            <br />
            <strong className="font-semibold text-white">Native Rust.</strong>{" "}
            Ultra-light. No account.
          </p>

          {/* Dual CTAs with download dropdown */}
          <div
            className="kuro-rise mt-10 flex flex-wrap items-center justify-center gap-3 relative z-30"
          >
            <div ref={dropdownRef} className="relative">
              <div
                className="inline-flex items-center min-h-[58px] rounded-full overflow-hidden"
                style={{
                  backgroundColor: palette.primaryHex,
                  color: palette.primaryTextHex,
                }}
              >
                {platform === "mobile" ? (
                  <SendToPcButton className="kuro-press inline-flex items-center gap-2.5 pl-[22px] pr-3 min-h-[58px] text-[15px] font-semibold leading-none tracking-[0.01em] hover:opacity-90" />
                ) : (
                  <a
                    href={getDownloadHref(platform)}
                    className="kuro-press inline-flex items-center gap-2.5 pl-[22px] pr-3 min-h-[58px] text-[15px] font-semibold leading-none tracking-[0.01em] hover:opacity-90"
                  >
                    <PlatformIcon className="w-[18px] h-[18px]" />
                    <span>{platformLabel}</span>
                  </a>
                )}
                <button
                  type="button"
                  onClick={() => setDropdownOpen((o) => !o)}
                  aria-expanded={dropdownOpen}
                  aria-label="Choose download format"
                  className="inline-flex items-center justify-center px-4 min-h-[58px] hover:bg-black/10 transition-colors"
                >
                  <ChevronDown
                    className={`w-4 h-4 transition-transform duration-150 ${
                      dropdownOpen ? "rotate-180" : ""
                    }`}
                  />
                </button>
              </div>
                {dropdownOpen && (
                  <div
                    className="kuro-fade absolute left-1/2 -translate-x-1/2 top-[calc(100%+12px)] w-[min(420px,calc(100vw-28px))] rounded-[20px] bg-[#333333] p-2.5 shadow-[0_18px_44px_rgba(0,0,0,0.45)] text-left z-50"
                  >
                    <div className="flex items-center justify-between px-3 pt-2 pb-2.5 text-[12px] text-[#b4b4b4]">
                      <span>Windows, macOS &amp; Linux</span>
                      <span className="font-mono">Tauri v2</span>
                    </div>

                    <a
                      href={getDownloadHref("windows")}
                      onClick={() => setDropdownOpen(false)}
                      className="w-full grid grid-cols-[40px_minmax(0,1fr)_auto] items-center gap-3 px-3 py-2.5 rounded-[14px] hover:bg-[#3f3f3f] transition-colors text-left"
                    >
                      <span className="w-10 h-10 rounded-xl bg-[#262626] flex items-center justify-center text-[#f5f5f5]">
                        <WindowsIcon className="w-4 h-4" />
                      </span>
                      <span className="min-w-0">
                        <strong className="block text-[15px] font-semibold text-[#f5f5f5]">
                          Windows (.exe)
                        </strong>
                        <span className="block text-[12px] text-[#b4b4b4]">
                          Windows 10 &amp; 11 (x64)
                        </span>
                      </span>
                      <span className="px-2 py-1 rounded-md bg-[#262626] text-[11px] font-mono font-semibold text-[#e4e4e4]">
                        .EXE
                      </span>
                    </a>

                    <a
                      href={getDownloadHref("macos")}
                      onClick={() => setDropdownOpen(false)}
                      className="w-full grid grid-cols-[40px_minmax(0,1fr)_auto] items-center gap-3 px-3 py-2.5 rounded-[14px] hover:bg-[#3f3f3f] transition-colors text-left"
                    >
                      <span className="w-10 h-10 rounded-xl bg-[#262626] flex items-center justify-center text-[#f5f5f5]">
                        <AppleIcon className="w-4 h-4" />
                      </span>
                      <span className="min-w-0">
                        <strong className="block text-[15px] font-semibold text-[#f5f5f5]">
                          macOS (.dmg Universal)
                        </strong>
                        <span className="block text-[12px] text-[#b4b4b4]">
                          Apple Silicon &amp; Intel
                        </span>
                      </span>
                      <span className="px-2 py-1 rounded-md bg-[#262626] text-[11px] font-mono font-semibold text-[#e4e4e4]">
                        .DMG
                      </span>
                    </a>

                    <a
                      href={getDownloadHref("linux")}
                      onClick={() => setDropdownOpen(false)}
                      className="w-full grid grid-cols-[40px_minmax(0,1fr)_auto] items-center gap-3 px-3 py-2.5 rounded-[14px] hover:bg-[#3f3f3f] transition-colors text-left"
                    >
                      <span className="w-10 h-10 rounded-xl bg-[#262626] flex items-center justify-center text-[#f5f5f5]">
                        <Terminal className="w-4 h-4" />
                      </span>
                      <span className="min-w-0">
                        <strong className="block text-[15px] font-semibold text-[#f5f5f5]">
                          Linux (AppImage)
                        </strong>
                        <span className="block text-[12px] text-[#b4b4b4]">
                          x86_64 · also .deb &amp; .rpm
                        </span>
                      </span>
                      <span className="px-2 py-1 rounded-md bg-[#262626] text-[11px] font-mono font-semibold text-[#e4e4e4]">
                        .APPIMAGE
                      </span>
                    </a>

                    <button
                      type="button"
                      onClick={() => {
                        setDropdownOpen(false);
                        onOpenDownload();
                      }}
                      className="w-full grid grid-cols-[40px_minmax(0,1fr)_auto] items-center gap-3 px-3 py-2.5 rounded-[14px] hover:bg-[#3f3f3f] transition-colors text-left"
                    >
                      <span className="w-10 h-10 rounded-xl bg-[#262626] flex items-center justify-center text-[#f5f5f5]">
                        <Cpu className="w-4 h-4" />
                      </span>
                      <span className="min-w-0">
                        <strong className="block text-[15px] font-semibold text-[#f5f5f5]">
                          RAM Comparison &amp; Specs
                        </strong>
                        <span className="block text-[12px] text-[#b4b4b4]">
                          44.8 MB vs 480 MB Electron
                        </span>
                      </span>
                      <Download className="w-4 h-4 text-[#b4b4b4]" />
                    </button>
                  </div>
                )}
            </div>

            <a
              href="#library"
              className="kuro-press inline-flex items-center justify-center min-h-[58px] px-6 rounded-full text-[15px] font-semibold bg-[#383838] hover:bg-[#484848] text-[#f5f5f5]"
            >
              Explore features
            </a>
          </div>

          <LiveStatsBar palette={palette} />
        </div>

        {/* Real Kuro Desktop App Screenshot inside Luminous Studio Frame */}
        <div
          className="kuro-rise w-full max-w-[1120px] mx-auto mt-14 sm:mt-[72px]"
        >
          <button
            type="button"
            onClick={() =>
              onOpenLightbox({
                src: `${import.meta.env.BASE_URL}screenshots/kuro-hero.webp`,
                alt: "Kuro Desktop home screen featuring ELDEN RING",
                caption:
                  "Kuro Desktop — Home screen, HD artwork slideshow, favorites bar, and active Kuro Boost",
              })
            }
            className="group relative block w-full rounded-[24px] p-3 sm:p-6 md:p-8 overflow-hidden text-left cursor-zoom-in"
            style={{ background: palette.studioMesh }}
          >
            <img
              src={`${import.meta.env.BASE_URL}screenshots/kuro-hero.webp`}
              srcSet={screenshotSrcSet(`${import.meta.env.BASE_URL}screenshots/kuro-hero.webp`)}
              sizes="(min-width: 1180px) 1056px, 92vw"
              alt="Kuro Desktop game launcher home screen with ELDEN RING artwork, favorites bar and Kuro Boost"
              width={1360}
              height={820}
              {...({ fetchpriority: "high" } as Record<string, string>)}
              className="w-full h-auto aspect-[1360/820] block rounded-[16px] sm:rounded-[18px] shadow-[0_24px_70px_rgba(0,0,0,0.45)] transition-transform duration-300 group-hover:scale-[1.008]"
            />
            <span className="pointer-events-none absolute right-6 bottom-6 sm:right-10 sm:bottom-10 inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-black/75 backdrop-blur-md text-[11px] font-medium text-white opacity-0 group-hover:opacity-100 transition-opacity">
              <Maximize2 className="w-3.5 h-3.5" />
              <span>Expand</span>
            </span>
          </button>
        </div>
      </div>
    </section>
  );
}
