import { useEffect, useState } from "react";
import { api, type LaptopPower } from "../lib/tauri";
import { useI18n } from "../lib/i18n";
import { CorbelSwitch } from "./CorbelSwitch";

/** Asus gaming laptops: full power during games. Nothing on other PCs. */
export function LaptopPowerCard() {
  const { pick } = useI18n();
  const [power, setPower] = useState<LaptopPower | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let alive = true;
    api.getLaptopPower().then((p) => alive && setPower(p)).catch(() => {});
    return () => {
      alive = false;
    };
  }, []);

  if (!power) return null;
  const save = (next: LaptopPower) => {
    setError(null);
    api.setLaptopPower(next).then(() => setPower(next)).catch((e) => setError(String(e)));
  };
  const title = pick("Mode Turbo en jeu", "Turbo mode in games", "Modo Turbo al jugar", "Turbo-Modus im Spiel", "Tryb Turbo w grze");
  const modes: [LaptopPower["after"], string][] = [
    ["balanced", pick("Équilibré", "Balanced", "Equilibrado", "Ausgewogen", "Zrównoważony")],
    ["silent", pick("Silencieux", "Silent", "Silencioso", "Leise", "Cichy")],
  ];
  return (
    <div className="rounded-2xl bg-white/[0.03] px-5 py-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <div className="text-sm font-medium text-white">{title}</div>
          <div className="text-xs text-white/45 mt-0.5 max-w-xl">
            {pick(
              "Donne plus de puissance à votre portable Asus pendant la partie. Les ventilateurs s'entendent plus. Seulement branché au secteur.",
              "Gives your Asus laptop more power while you play. The fans get louder. Only when plugged in.",
              "Da más potencia a tu portátil Asus durante la partida. Los ventiladores se oyen más. Solo enchufado.",
              "Gibt deinem Asus-Laptop beim Spielen mehr Leistung. Die Lüfter werden lauter. Nur am Netzteil.",
              "Daje laptopowi Asus więcej mocy podczas gry. Wentylatory są głośniejsze. Tylko na zasilaczu."
            )}
          </div>
        </div>
        <CorbelSwitch on={power.turbo} label={title} onChange={(turbo) => save({ ...power, turbo })} />
      </div>
      {power.turbo && (
        <div className="mt-4 pt-4 border-t border-white/[0.06] flex flex-wrap items-center justify-between gap-3">
          <span className="text-xs text-white/60">{pick("Mode remis après la partie", "Mode set back after the game", "Modo al terminar la partida", "Modus nach dem Spiel", "Tryb po zakończeniu gry")}</span>
          <div className="flex rounded-full bg-white/[0.06] p-0.5">
            {modes.map(([id, label]) => (
              <button
                key={id}
                type="button"
                aria-pressed={power.after === id}
                onClick={() => save({ ...power, after: id })}
                className={`h-7 px-3 rounded-full text-xs font-semibold transition ${power.after === id ? "bg-white text-zinc-950" : "text-white/60 hover:text-white"}`}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
      )}
      {error && <p className="mt-2 text-xs text-red-300">{error}</p>}
    </div>
  );
}
