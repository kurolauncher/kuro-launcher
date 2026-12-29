import { useEffect, useState } from "react";
import { ShieldAlert } from "./icons";
import type { Game } from "../types";
import { api, type GamePerf } from "../lib/tauri";
import { usePlatformInfo } from "../lib/platformInfo";
import { useI18n } from "../lib/i18n";
import { CorbelSwitch } from "./CorbelSwitch";

/** Performance settings of one game (Windows), on its page. */
export function GamePerfCard({ game }: { game: Game }) {
  const { pick } = useI18n();
  const platform = usePlatformInfo();
  const [perf, setPerf] = useState<GamePerf | null>(null);
  const [error, setError] = useState<string | null>(null);
  const windows = platform?.os === "windows";

  useEffect(() => {
    let alive = true;
    setPerf(null);
    setError(null);
    if (windows && (game.install_dir || game.exe_path)) {
      api.getGamePerf(game.id).then((p) => alive && setPerf(p)).catch(() => {});
    }
    return () => {
      alive = false;
    };
  }, [game.id, game.install_dir, game.exe_path, windows]);

  if (!perf) return null;
  const title = pick("Priorité haute pour ce jeu", "High priority for this game", "Prioridad alta para este juego", "Hohe Priorität für dieses Spiel", "Wysoki priorytet dla tej gry");
  return (
    <div className="rounded-2xl bg-zinc-900 p-5 flex flex-col gap-4">
      <h2 className="text-sm font-semibold text-white">{pick("Performances", "Performance", "Rendimiento", "Leistung", "Wydajność")}</h2>
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0">
          <div className="text-sm text-white/90">{title}</div>
          <p className="mt-0.5 text-xs text-white/45 leading-relaxed">
            {perf.anti_cheat ? (
              <span className="inline-flex items-start gap-1.5">
                <ShieldAlert className="w-3.5 h-3.5 mt-0.5 shrink-0" />
                {pick(
                  `Impossible ici : ${perf.anti_cheat} surveille ce jeu.`,
                  `Not possible here: ${perf.anti_cheat} watches this game.`,
                  `No es posible aquí: ${perf.anti_cheat} vigila este juego.`,
                  `Hier nicht möglich: ${perf.anti_cheat} überwacht dieses Spiel.`,
                  `Tutaj niemożliwe: ${perf.anti_cheat} pilnuje tej gry.`
                )}
              </span>
            ) : (
              pick(
                "Le boost ralentit déjà les autres applis. À essayer seulement si le jeu saccade encore.",
                "The boost already slows down other apps. Only worth trying if the game still stutters.",
                "El boost ya frena las demás apps. Pruébalo solo si el juego sigue dando tirones.",
                "Der Boost bremst andere Apps bereits. Nur testen, wenn das Spiel noch ruckelt.",
                "Boost już spowalnia inne aplikacje. Wypróbuj tylko, jeśli gra nadal się zacina."
              )
            )}
          </p>
        </div>
        {!perf.anti_cheat && (
          <CorbelSwitch
            on={perf.adjust_game}
            label={title}
            onChange={(on) => {
              setError(null);
              api.setGameAdjust(game.id, on).then(() => setPerf({ ...perf, adjust_game: on })).catch((e) => setError(String(e)));
            }}
          />
        )}
      </div>
      {error && <p className="text-xs text-red-300">{error}</p>}
    </div>
  );
}
