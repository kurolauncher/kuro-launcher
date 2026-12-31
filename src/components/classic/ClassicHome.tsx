import { useEffect, useRef, useState, type ComponentProps } from "react";
import type { Game, GameCollection } from "../../types";
import { useI18n } from "../../lib/i18n";
import { gameImageEditor } from "../../plugins/builtin/covers";
import { GameSheet, ImageEditorDialog, MoreMenu, useGameInfo } from "../GameSheet";
import { HeroDetails } from "../HeroDetails";
import { ChevronDown } from "../icons";

type HeroProps = Omit<ComponentProps<typeof HeroDetails>, "game" | "onOpenDetails" | "children">;

interface ClassicHomeProps extends HeroProps {
  game: Game;
  hasFriendsDock: boolean;
  gameDailyMinutes?: Record<string, number>;
  hasCustomHero: boolean;
  onSetHero: (url: string) => Promise<void>;
  collections: GameCollection[];
  onChangeCollections: (next: GameCollection[]) => void;
  onHome: boolean;
  onToggleHome: (game: Game, visible: boolean) => void;
  onOpenFolder: (game: Game) => void;
}

/** The classic home: the selected game on the whole screen, its details below. */
export function ClassicHome({
  game,
  hasFriendsDock,
  gameDailyMinutes,
  hasCustomHero,
  onSetHero,
  collections,
  onChangeCollections,
  onHome,
  onToggleHome,
  onOpenFolder,
  ...hero
}: ClassicHomeProps) {
  const { pick } = useI18n();
  const sheetRef = useRef<HTMLElement>(null);
  // Built on the first scroll: flicking through games costs nothing.
  const [seenId, setSeenId] = useState<string | null>(null);
  const seen = seenId === game.id;
  const info = useGameInfo(game, seen);
  const [customizing, setCustomizing] = useState(false);

  useEffect(() => {
    const el = sheetRef.current;
    if (!el) return;
    const observer = new IntersectionObserver(([entry]) => {
      if (entry.isIntersecting) setSeenId(game.id);
      // It touches the bottom of the screen from the start: wait for a few pixels.
    }, { rootMargin: "0px 0px -8px 0px" });
    observer.observe(el);
    return () => observer.disconnect();
  }, [game.id]);

  const side = `pl-28 ${hasFriendsDock ? "pr-28" : "pr-10"}`;
  const more = pick("Voir les détails", "See details", "Ver detalles", "Details ansehen", "Zobacz szczegóły");

  return (
    <>
      <main className={`relative h-screen w-full flex items-center pt-16 pb-20 ${side}`}>
        <HeroDetails game={game} {...hero}>
          <MoreMenu
            round
            game={game}
            website={seen ? info.details?.website ?? null : null}
            collections={collections}
            onChangeCollections={onChangeCollections}
            onHome={onHome}
            onToggleHome={onToggleHome}
            onCustomize={gameImageEditor ? () => setCustomizing(true) : undefined}
            onOpenFolder={onOpenFolder}
            onResetHero={hasCustomHero ? () => void onSetHero("") : undefined}
          />
        </HeroDetails>
        <button
          type="button"
          onClick={() => sheetRef.current?.scrollIntoView({ behavior: "smooth" })}
          title={more}
          aria-label={more}
          className="absolute bottom-4 left-1/2 -translate-x-1/2 w-11 h-11 rounded-full flex items-center justify-center text-white/50 hover:text-white transition-colors"
        >
          <ChevronDown className="w-6 h-6" />
        </button>
      </main>

      <section ref={sheetRef} aria-label={game.name} className={`relative min-h-screen bg-zinc-950 pt-24 pb-16 ${side}`}>
        {seen && <GameSheet key={game.id} game={game} info={info} gameDailyMinutes={gameDailyMinutes} onSetHero={onSetHero} />}
      </section>

      {customizing && <ImageEditorDialog game={game} onClose={() => setCustomizing(false)} />}
    </>
  );
}
