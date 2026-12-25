import { useEffect, useState } from "react";
import { ExternalLink } from "lucide-react";
import type { Game } from "../types";
import { api, type GameTimes } from "../lib/tauri";
import { useI18n } from "../lib/i18n";

/** Sources without a story to finish: instances, emulated mods and online-only games. */
const NO_ENDING = new Set(["riot", "roblox", "prism", "curseforge", "modrinth", "oneclient", "norisk", "horizon", "atlauncher", "gdlauncher", "mcclient", "cartridges", "retrac"]);

/** Time to finish the game on its page; a HowLongToBeat link when no time is known. */
export function TimeToBeatRow({ game }: { game: Game }) {
  const { pick, lang } = useI18n();
  const [times, setTimes] = useState<GameTimes | null>(null);
  const skip = NO_ENDING.has(game.source);

  useEffect(() => {
    setTimes(null);
    if (skip) return;
    let alive = true;
    void api
      .getTimeToBeat(game.source, game.appid ?? "", game.name)
      .then((t) => alive && setTimes(t))
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [game.source, game.appid, game.name, skip]);

  if (skip) return null;

  const hours = (min: number) =>
    min < 60
      ? `${min} min`
      : `${(min < 600 ? Math.round(min / 30) / 2 : Math.round(min / 60)).toLocaleString(lang === "en" ? "en-US" : lang)} h`;
  const lines: [string, number | null][] = [
    [pick("Histoire", "Story", "Historia", "Story", "Fabuła"), times?.story ?? null],
    [pick("Avec les extras", "With extras", "Con extras", "Mit Extras", "Z dodatkami"), times?.extras ?? null],
    [pick("À 100 %", "100%", "Al 100 %", "100 %", "Na 100%"), times?.complete ?? null],
  ];
  const known = lines.filter((l): l is [string, number] => l[1] !== null);

  return (
    <div className="flex items-start justify-between gap-4 py-2.5 border-t border-white/[0.06] first:border-t-0">
      <span className="text-xs text-white/45 shrink-0">
        {pick("Temps pour finir", "Time to finish", "Tiempo para terminar", "Zeit bis zum Ende", "Czas ukończenia")}
      </span>
      {known.length > 0 ? (
        <span className="text-sm text-white/85 text-right min-w-0" title={pick("Moyennes des joueurs, via IGDB", "Player averages, from IGDB", "Medias de los jugadores, de IGDB", "Durchschnitt der Spieler, von IGDB", "Średnie graczy, z IGDB")}>
          {known.map(([label, min]) => (
            <span key={label} className="block">
              <span className="text-white/45">{label}</span> {hours(min)}
            </span>
          ))}
        </span>
      ) : (
        <button
          type="button"
          onClick={() => void api.openLink(`https://howlongtobeat.com/?q=${encodeURIComponent(game.name)}`).catch(() => {})}
          className="inline-flex items-center gap-1.5 text-sm text-white/85 hover:text-white transition"
        >
          HowLongToBeat
          <ExternalLink className="w-3.5 h-3.5 text-white/45" strokeWidth={1.75} />
        </button>
      )}
    </div>
  );
}
