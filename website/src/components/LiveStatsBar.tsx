import { activePlayers, useLiveStats } from "../data/liveStats";
import { useI18n } from "../i18n";
import { RollingNumber } from "./RollingNumber";

/** Live counters under the download button, from the usage stats players agreed to share. */
export function LiveStatsBar() {
  const stats = useLiveStats();
  const { locale, t } = useI18n();
  const items = [
    activePlayers(stats, t.stats),
    { value: stats.games_launched, label: t.stats.launched },
    { value: stats.hours_played, label: t.stats.hours },
    { value: stats.downloads, label: t.stats.downloads },
  ];

  return (
    <ul
      aria-label={t.stats.label}
      className="kuro-enter [--delay:240ms] mt-10 mx-auto max-w-[760px] grid grid-cols-2 sm:grid-cols-4 gap-x-4 gap-y-6"
    >
      {items.map((item, i) => (
        <li key={i} className="flex flex-col items-center gap-1">
          <span className="text-[26px] sm:text-[30px] font-semibold leading-none tracking-[-0.04em] tabular-nums text-[#f5f5f5]">
            <RollingNumber value={item.value} locale={locale} delay={i * 110} />
          </span>
          <span className="text-[13px] text-center text-[#b4b4b4]">{item.label}</span>
        </li>
      ))}
    </ul>
  );
}
