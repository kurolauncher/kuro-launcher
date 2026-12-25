import { useMemo } from "react";
import { X } from "lucide-react";
import type { AppSettings, Game } from "../types";
import { api } from "../lib/tauri";
import { isHiddenFromDiscord } from "../lib/homeVisibility";
import { useI18n } from "../lib/i18n";

/** Games that never show in the Discord status: chips to remove, a list to add. */
export function DiscordHiddenGames({
  games,
  settings,
  onSettingsChanged,
}: {
  games: Game[];
  settings: AppSettings;
  onSettingsChanged: (settings: AppSettings) => void;
}) {
  const { pick } = useI18n();
  const sorted = useMemo(() => [...games].sort((a, b) => a.name.localeCompare(b.name)), [games]);
  const hidden = sorted.filter((g) => isHiddenFromDiscord(g, settings));
  const shown = sorted.filter((g) => !isHiddenFromDiscord(g, settings));

  const setVisible = (id: string, visible: boolean) =>
    void api.setDiscordVisibility(id, visible).then(onSettingsChanged).catch(() => {});

  const addLabel = pick("Masquer un jeu…", "Hide a game…", "Ocultar un juego…", "Spiel ausblenden…", "Ukryj grę…");

  return (
    <div className="flex flex-col gap-2.5">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="min-w-0">
          <div className="text-sm font-semibold text-white">
            {pick(
              "Jeux masqués du statut",
              "Games hidden from the status",
              "Juegos ocultos del estado",
              "Im Status ausgeblendete Spiele",
              "Gry ukryte w statusie"
            )}
          </div>
          <div className="text-xs text-white/50 mt-0.5">
            {pick(
              "Discord montre le jeu suivant à la place. Les outils (viseurs, fonds d'écran) sont masqués d'office.",
              "Discord shows the next running game instead. Tools (crosshairs, wallpapers) are hidden by default.",
              "Discord muestra el siguiente juego en su lugar. Las herramientas (miras, fondos) se ocultan por defecto.",
              "Discord zeigt stattdessen das nächste laufende Spiel. Tools (Fadenkreuze, Hintergründe) sind standardmäßig ausgeblendet.",
              "Discord pokazuje zamiast nich następną uruchomioną grę. Narzędzia (celowniki, tapety) są ukryte domyślnie."
            )}
          </div>
        </div>
        <select
          value=""
          aria-label={addLabel}
          disabled={shown.length === 0}
          onChange={(e) => e.target.value && setVisible(e.target.value, false)}
          className="h-9 max-w-[220px] px-3 rounded-xl bg-zinc-800 border border-white/10 text-xs text-white focus:outline-none focus:border-white/30 transition disabled:opacity-40"
        >
          <option value="">{addLabel}</option>
          {shown.map((g) => (
            <option key={g.id} value={g.id}>
              {g.name}
            </option>
          ))}
        </select>
      </div>
      {hidden.length > 0 && (
        <div className="flex flex-wrap gap-1.5">
          {hidden.map((g) => (
            <button
              key={g.id}
              type="button"
              onClick={() => setVisible(g.id, true)}
              title={pick("Montrer à nouveau", "Show again", "Mostrar de nuevo", "Wieder anzeigen", "Pokaż ponownie")}
              className="h-7 pl-3 pr-2 rounded-full bg-white/[0.08] hover:bg-white/[0.15] inline-flex items-center gap-1.5 text-xs text-white/80 transition"
            >
              {g.name}
              <X className="w-3 h-3 text-white/50" />
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
