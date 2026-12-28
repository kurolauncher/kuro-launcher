import type { PaletteConfig } from "../data/kuroData";
import { activePlayers, useLiveStats } from "../data/liveStats";
import { useI18n } from "../i18n";

/** Live counters under the download button, from Kuro's anonymous usage stats. */
export function LiveStatsBar({ palette }: { palette: PaletteConfig }) {
  const stats = useLiveStats();
  const { locale, t } = useI18n();
  const active = activePlayers(stats, t.stats);
  const items = [
    active,
    { value: stats.games_launched, label: t.stats.launched, live: false },
    { value: stats.hours_played, label: t.stats.hours, live: false },
    { value: stats.downloads, label: t.stats.downloads, live: false },
  ];

  return (
    <ul
      aria-label={t.stats.label}
      className="kuro-rise mt-10 mx-auto max-w-[760px] grid grid-cols-2 sm:grid-cols-4 gap-x-4 gap-y-6"
    >
      {items.map((item, i) => (
        <li key={i} className="flex flex-col items-center gap-1">
          <span className="inline-flex items-center gap-2 text-[26px] sm:text-[30px] font-semibold leading-none tracking-[-0.04em] tabular-nums text-[#f5f5f5]">
            {item.live && (
              <span aria-hidden="true" className="relative flex w-2 h-2">
                <span
                  className="absolute inset-0 rounded-full opacity-60 motion-safe:animate-ping"
                  style={{ backgroundColor: palette.accentHex }}
                />
                <span className="relative w-2 h-2 rounded-full" style={{ backgroundColor: palette.accentHex }} />
              </span>
            )}
            {item.value.toLocaleString(locale)}
          </span>
          <span className="text-[13px] text-center text-[#b4b4b4]">{item.label}</span>
        </li>
      ))}
    </ul>
  );
}
