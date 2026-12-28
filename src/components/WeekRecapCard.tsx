import { useEffect, useMemo, useRef, useState } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { Copy, Download } from "./icons";
import type { AccentPalette, CaptureItem, Game, PlaytimeAnalytics } from "../types";
import { api } from "../lib/tauri";
import { paletteSeries } from "../lib/palette";
import { buildWeekRecap, drawWeekRecap } from "../lib/weekRecap";
import { useI18n } from "../lib/i18n";

/** The last seven days as a picture to share. */
export function WeekRecapCard({ games, analytics, palette }: { games: Game[]; analytics: PlaytimeAnalytics; palette: AccentPalette }) {
  const { pick, lang, locale } = useI18n();
  const [captures, setCaptures] = useState<CaptureItem[] | null>(null);
  const [image, setImage] = useState<{ blob: Blob; url: string } | null>(null);
  const [message, setMessage] = useState("");

  useEffect(() => {
    let alive = true;
    api.listCaptures().catch(() => []).then((c) => alive && setCaptures(c));
    return () => {
      alive = false;
    };
  }, []);

  const recap = useMemo(() => (captures ? buildWeekRecap(analytics, games, captures) : null), [analytics, games, captures]);
  const accent = paletteSeries(palette)[0];

  // The library is read again every few seconds: only draw when something shown changed.
  const latest = useRef(recap);
  latest.current = recap;
  const shown =
    recap && recap.minutes > 0
      ? JSON.stringify([
          recap.days,
          recap.previousMinutes,
          recap.top.map((t) => [t.name, t.minutes, t.game?.cover_url, t.game?.hero_url]),
          recap.gamesPlayed,
          recap.clipCount,
          recap.bestClips.map((c) => c.path),
          lang,
          accent,
        ])
      : null;

  useEffect(() => {
    const recap = latest.current;
    if (!shown || !recap) return;
    const { gamesPlayed: g, clipCount: c, previousMinutes } = recap;
    const change = previousMinutes > 0 ? Math.round((recap.minutes / previousMinutes - 1) * 100) : null;
    const sign = change === null ? "" : `${change > 0 ? "+" : ""}${change} %`;
    let url: string | null = null;
    let alive = true;
    drawWeekRecap(
      recap,
      {
        title: pick("Ma semaine de jeu", "My week in games", "Mi semana de juego", "Meine Spielwoche", "Mój tydzień z grami"),
        playtime: pick("de jeu", "played", "de juego", "gespielt", "gry"),
        change: sign && pick(`${sign} par rapport aux 7 jours d'avant`, `${sign} vs the 7 days before`, `${sign} respecto a los 7 días anteriores`, `${sign} zu den 7 Tagen davor`, `${sign} wobec poprzednich 7 dni`),
        games: pick(`${g} ${g > 1 ? "jeux" : "jeu"}`, `${g} ${g === 1 ? "game" : "games"}`, `${g} ${g === 1 ? "juego" : "juegos"}`, `${g} ${g === 1 ? "Spiel" : "Spiele"}`, `Gry: ${g}`),
        clips: c === 0 ? "" : pick(`${c} ${c > 1 ? "clips" : "clip"}`, `${c} ${c === 1 ? "clip" : "clips"}`, `${c} ${c === 1 ? "clip" : "clips"}`, `${c} ${c === 1 ? "Clip" : "Clips"}`, `Klipy: ${c}`),
        bestClips: pick("Mes meilleurs clips", "My best clips", "Mis mejores clips", "Meine besten Clips", "Moje najlepsze klipy"),
      },
      accent,
      locale
    )
      .then((blob) => {
        if (!alive) return;
        url = URL.createObjectURL(blob);
        setImage({ blob, url });
      })
      .catch((e) => alive && setMessage(String(e)));
    return () => {
      alive = false;
      if (url) URL.revokeObjectURL(url);
    };
    // `shown` holds everything the picture depends on.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [shown]);

  const run = async (work: () => Promise<string | null>) => {
    setMessage("");
    try {
      setMessage((await work()) ?? "");
    } catch (e) {
      setMessage(String(e));
    }
  };
  const copy = () =>
    run(async () => {
      if (!image) return null;
      await navigator.clipboard.write([new ClipboardItem({ "image/png": image.blob })]);
      return pick("Image copiée : colle-la où tu veux", "Image copied: paste it anywhere", "Imagen copiada: pégala donde quieras", "Bild kopiert: überall einfügbar", "Skopiowano obraz: wklej go gdziekolwiek");
    });
  const saveFile = () =>
    run(async () => {
      if (!image) return null;
      const path = await save({ defaultPath: "kuro-semaine.png", filters: [{ name: "PNG", extensions: ["png"] }] });
      if (!path) return null;
      await api.saveRecapImage(path, new Uint8Array(await image.blob.arrayBuffer()));
      return pick("Image enregistrée", "Image saved", "Imagen guardada", "Bild gespeichert", "Zapisano obraz");
    });

  const button = "h-10 px-5 rounded-xl text-sm font-semibold inline-flex items-center gap-2 transition-colors disabled:opacity-40";
  return (
    <div className="rounded-2xl bg-white/[0.05] p-6 flex flex-wrap items-center gap-8">
      {recap && recap.minutes > 0 && (
        <div className="w-[216px] aspect-[4/5] shrink-0 rounded-xl overflow-hidden bg-white/[0.04]">
          {image && <img src={image.url} alt="" className="w-full h-full object-cover" />}
        </div>
      )}
      <div className="min-w-[240px] flex-1">
        <h3 className="text-lg font-bold text-white">
          {pick("Ta semaine à partager", "Your week, ready to share", "Tu semana para compartir", "Deine Woche zum Teilen", "Twój tydzień do udostępnienia")}
        </h3>
        <p className="mt-1.5 text-sm text-white/60 leading-relaxed max-w-md">
          {recap && recap.minutes === 0
            ? pick("Joue un peu cette semaine et ton récap apparaîtra ici.", "Play a little this week and your recap will show up here.", "Juega un poco esta semana y tu resumen aparecerá aquí.", "Spiel diese Woche etwas, dann erscheint hier dein Rückblick.", "Zagraj trochę w tym tygodniu, a podsumowanie pojawi się tutaj.")
            : pick("Tes 7 derniers jours en une image : temps de jeu, jeux préférés et meilleurs clips.", "Your last 7 days in one image: playtime, top games and best clips.", "Tus últimos 7 días en una imagen: tiempo de juego, juegos favoritos y mejores clips.", "Deine letzten 7 Tage in einem Bild: Spielzeit, Top-Spiele und beste Clips.", "Ostatnie 7 dni na jednym obrazie: czas gry, ulubione gry i najlepsze klipy.")}
        </p>
        {recap && recap.minutes > 0 && (
          <div className="mt-5 flex flex-wrap gap-2">
            <button type="button" disabled={!image} onClick={() => void copy()} className={`${button} bg-white text-zinc-950 hover:bg-zinc-200`}>
              <Copy className="w-4 h-4" />
              {pick("Copier l'image", "Copy image", "Copiar imagen", "Bild kopieren", "Kopiuj obraz")}
            </button>
            <button type="button" disabled={!image} onClick={() => void saveFile()} className={`${button} bg-white/[0.08] text-white hover:bg-white/[0.14]`}>
              <Download className="w-4 h-4" />
              {pick("Enregistrer", "Save", "Guardar", "Speichern", "Zapisz")}
            </button>
          </div>
        )}
        <p role="status" className="mt-3 min-h-5 text-sm text-white/70">{message}</p>
      </div>
    </div>
  );
}
