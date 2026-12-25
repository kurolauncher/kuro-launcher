import { TriangleAlert } from "lucide-react";
import type { Game } from "../types";
import { mayRefuseKuro } from "../lib/launchWarning";
import { useI18n } from "../lib/i18n";

/** Marks games that can refuse to start from another launcher than their own. */
export function LaunchWarningBadge({ game }: { game: Game }) {
  const { pick } = useI18n();
  const launcher = mayRefuseKuro(game);
  if (launcher === null) return null;
  const own = launcher || pick("son propre launcher", "its own launcher", "su propio launcher", "seinem eigenen Launcher", "własnego launchera");
  return (
    <span
      title={pick(
        `Ce jeu peut refuser de démarrer depuis un autre launcher. Si c'est le cas, lancez-le depuis ${own}.`,
        `This game can refuse to start from another launcher. If it does, start it from ${own}.`,
        `Este juego puede negarse a iniciar desde otro launcher. Si ocurre, inícialo desde ${own}.`,
        `Dieses Spiel kann den Start aus einem anderen Launcher verweigern. Starte es dann aus ${own}.`,
        `Ta gra może odmówić uruchomienia z innego launchera. W takim przypadku uruchom ją z ${own}.`
      )}
      className="inline-flex items-center gap-1.5 h-6 px-2.5 rounded-full bg-amber-400/90 text-zinc-950 text-[11px] font-bold"
    >
      <TriangleAlert className="w-3 h-3" strokeWidth={2.25} />
      {pick("Peut ne pas démarrer depuis Kuro", "May not start from Kuro", "Puede no iniciar desde Kuro", "Startet evtl. nicht aus Kuro", "Może nie ruszyć z Kuro")}
    </span>
  );
}
