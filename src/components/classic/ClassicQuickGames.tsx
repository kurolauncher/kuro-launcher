import { useEffect, useMemo, useState } from "react";
import { Gamepad2 } from "../icons";
import type { Game } from "../../types";
import { resolveImageSrc } from "../../lib/tauri";
import { fallbackArt } from "../../lib/fallbackArt";

function GameDockIcon({
  game,
  isSelected,
  onClick,
}: {
  game: Game;
  isSelected: boolean;
  onClick: () => void;
}) {
  const [imgIdx, setImgIdx] = useState(0);

  const candidates = useMemo(() => {
    const raw: string[] = [];
    if (game.icon_url) raw.push(resolveImageSrc(game.icon_url));
    if (game.cover_url) raw.push(resolveImageSrc(game.cover_url));
    if (game.hero_url) raw.push(resolveImageSrc(game.hero_url));
    if (game.source === "steam" && game.appid) {
      raw.push(
        `https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/${game.appid}/capsule_231x87.jpg`
      );
      raw.push(
        `https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/${game.appid}/library_600x900.jpg`
      );
    }
    raw.push(fallbackArt(game));
    return Array.from(new Set(raw.filter(Boolean)));
  }, [game.id, game.name, game.icon_url, game.cover_url, game.hero_url, game.source, game.appid]);

  useEffect(() => {
    setImgIdx(0);
  }, [game.id, candidates]);

  const activeSrc = imgIdx < candidates.length ? candidates[imgIdx] : "";

  return (
    <div className="relative group/dockitem">
      <button
        type="button"
        onClick={onClick}
        aria-label={game.name}
        className={`relative w-8 h-8 rounded-lg overflow-hidden transition-opacity duration-150 flex items-center justify-center bg-zinc-900 ${
          isSelected
            ? "ring-2 ring-white/85 opacity-100"
            : "opacity-70 hover:opacity-100"
        }`}
      >
        {activeSrc ? (
          <img
            src={activeSrc}
            alt={game.name}
            decoding="async"
            onError={() => setImgIdx((prev) => prev + 1)}
            className="w-full h-full object-cover"
          />
        ) : (
          <Gamepad2 className="w-4 h-4 text-white/60" strokeWidth={1.75} />
        )}
      </button>

      {/* Stylized hover tooltip */}
      <div className="pointer-events-none opacity-0 group-hover/dockitem:opacity-100 transition-opacity duration-150 absolute top-11 left-1/2 -translate-x-1/2 z-50 whitespace-nowrap px-2.5 py-1 rounded-lg bg-zinc-800 text-[11px] font-medium text-white shadow-2xl">
        {game.name}
      </div>
    </div>
  );
}

/** The classic home's shortcuts: favourites, then the last games played. */
export function ClassicQuickGames({
  games,
  selectedGameId,
  onSelectGame,
}: {
  games: Game[];
  selectedGameId: string | null;
  onSelectGame: (game: Game) => void;
}) {
  if (games.length === 0) return null;
  return (
    <div className="pointer-events-auto h-11 flex items-center gap-1.5 px-1.5 rounded-2xl bg-zinc-900 shadow-[0_10px_30px_rgba(0,0,0,0.5)]">
      {games.map((game) => (
        <GameDockIcon
          key={game.id}
          game={game}
          isSelected={game.id === selectedGameId}
          onClick={() => onSelectGame(game)}
        />
      ))}
    </div>
  );
}
