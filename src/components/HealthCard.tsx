import { useEffect, useState } from "react";
import { AlertTriangle, Check, Info } from "./icons";
import { api, type HealthItem } from "../lib/tauri";
import { useI18n } from "../lib/i18n";

/** What in Windows holds games back on this PC. Kuro changes nothing here. */
export function HealthCard() {
  const { pick } = useI18n();
  const [items, setItems] = useState<HealthItem[]>([]);
  const [showAll, setShowAll] = useState(false);

  useEffect(() => {
    const load = () => void api.getGamingHealth().then(setItems).catch(() => {});
    load();
    // Back from the Windows page: the line may have changed.
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  }, []);

  if (items.length === 0) return null;

  const words = ({ id, state, value }: HealthItem): [title: string, text: string] => {
    const ok = state === "ok";
    const [a, b] = value.split("/");
    switch (id) {
      case "screen":
        return [
          pick(`Écran à ${a} Hz`, `Screen at ${a} Hz`, `Pantalla a ${a} Hz`, `Bildschirm mit ${a} Hz`, `Ekran ${a} Hz`),
          ok
            ? pick("C'est son maximum.", "That's its maximum.", "Es su máximo.", "Das ist das Maximum.", "To jego maksimum.")
            : pick(`Il peut monter à ${b} Hz : c'est le réglage qui se voit le plus.`, `It can go up to ${b} Hz: the setting you notice most.`, `Puede llegar a ${b} Hz: es el ajuste que más se nota.`, `Er schafft ${b} Hz: die Einstellung, die man am meisten merkt.`, `Może działać w ${b} Hz: to najbardziej widoczne ustawienie.`),
        ];
      case "game_mode":
        return [
          pick("Mode Jeu de Windows", "Windows Game Mode", "Modo Juego de Windows", "Windows-Spielmodus", "Tryb gry Windows"),
          ok
            ? pick("Activé.", "On.", "Activado.", "Aktiviert.", "Włączony.")
            : pick("Coupé. Windows peut lancer des mises à jour en pleine partie.", "Off. Windows may install updates mid-game.", "Desactivado. Windows puede instalar actualizaciones en plena partida.", "Aus. Windows kann mitten im Spiel Updates installieren.", "Wyłączony. Windows może instalować aktualizacje w trakcie gry."),
        ];
      case "windowed":
        return [
          pick("Jeux fenêtrés optimisés", "Optimized windowed games", "Juegos en ventana optimizados", "Optimierte Fensterspiele", "Optymalizacja gier w oknie"),
          ok
            ? pick("Activé.", "On.", "Activado.", "Aktiviert.", "Włączone.")
            : pick("Coupé. L'activer réduit la latence des jeux en fenêtre sans bordure.", "Off. Turning it on lowers latency in borderless games.", "Desactivado. Activarlo reduce la latencia en ventana sin bordes.", "Aus. Aktiviert senkt es die Latenz im randlosen Fenster.", "Wyłączone. Włączenie zmniejsza opóźnienie w oknie bez ramek."),
        ];
      case "ram":
        return [
          pick(`${a} Go de mémoire libre sur ${b}`, `${a} GB of memory free out of ${b}`, `${a} GB de memoria libre de ${b}`, `${a} GB von ${b} GB Speicher frei`, `${a} GB wolnej pamięci z ${b}`),
          ok
            ? pick("Suffisant pour jouer.", "Enough to play.", "Suficiente para jugar.", "Genug zum Spielen.", "Wystarczy do gry.")
            : pick("Fermez les applis inutiles avant de jouer, à commencer par le navigateur.", "Close unused apps before playing, starting with the browser.", "Cierra las apps que no uses antes de jugar, empezando por el navegador.", "Schließe vor dem Spielen unnötige Apps, zuerst den Browser.", "Przed grą zamknij zbędne aplikacje, zacznij od przeglądarki."),
        ];
      case "disk":
        return [
          pick(`${b} Go libres sur ${a}`, `${b} GB free on ${a}`, `${b} GB libres en ${a}`, `${b} GB frei auf ${a}`, `${b} GB wolnego na ${a}`),
          ok
            ? pick("Assez de place.", "Enough room.", "Espacio suficiente.", "Genug Platz.", "Wystarczająco miejsca.")
            : pick("Presque plein : un SSD ralentit et les mises à jour de jeux échouent.", "Almost full: SSDs slow down and game updates fail.", "Casi lleno: el SSD se ralentiza y las actualizaciones fallan.", "Fast voll: SSDs werden langsamer und Spiel-Updates scheitern.", "Prawie pełny: SSD zwalnia, a aktualizacje gier się nie udają."),
        ];
      case "recorders":
        return [
          ok ? pick("Un seul outil de clips", "Only one clip tool", "Una sola herramienta de clips", "Nur ein Clip-Tool", "Tylko jedno narzędzie do klipów") : value,
          ok
            ? pick("Aucune autre appli d'enregistrement ouverte.", "No other recording app open.", "Ninguna otra app de grabación abierta.", "Keine andere Aufnahme-App geöffnet.", "Brak innych aplikacji nagrywających.")
            : pick("Ouvert en même temps que Kuro. Deux enregistrements à la fois coûtent des images.", "Open alongside Kuro. Two recordings at once cost frames.", "Abierto a la vez que Kuro. Dos grabaciones a la vez cuestan fotogramas.", "Läuft neben Kuro. Zwei Aufnahmen gleichzeitig kosten Bilder.", "Działa razem z Kuro. Dwa nagrania naraz kosztują klatki."),
        ];
      case "battery":
        return [
          pick("Sur batterie", "On battery", "Con batería", "Im Akkubetrieb", "Na baterii"),
          pick("Branchez le PC : la carte graphique est bridée sur batterie.", "Plug the PC in: the graphics card is limited on battery.", "Enchufa el PC: la gráfica va limitada con batería.", "Schließe den PC an: Im Akkubetrieb ist die Grafikkarte gedrosselt.", "Podłącz komputer: na baterii karta graficzna jest ograniczona."),
        ];
      case "platform_clock":
        return [
          pick("Ancienne horloge forcée", "Old clock forced", "Reloj antiguo forzado", "Alte Uhr erzwungen", "Wymuszony stary zegar"),
          pick("Un « guide FPS » a activé useplatformclock. À annuler dans un terminal administrateur : bcdedit /deletevalue useplatformclock", "An \"FPS guide\" turned on useplatformclock. Undo it in an administrator terminal: bcdedit /deletevalue useplatformclock", "Una «guía de FPS» activó useplatformclock. Deshazlo en una terminal de administrador: bcdedit /deletevalue useplatformclock", "Ein „FPS-Guide“ hat useplatformclock aktiviert. Rückgängig im Admin-Terminal: bcdedit /deletevalue useplatformclock", "Jakiś „poradnik FPS” włączył useplatformclock. Cofnij w terminalu administratora: bcdedit /deletevalue useplatformclock"),
        ];
      case "windows":
        return [
          `Windows ${value}`,
          ok
            ? pick("Encore mis à jour par Microsoft.", "Still updated by Microsoft.", "Microsoft aún la actualiza.", "Wird noch von Microsoft aktualisiert.", "Nadal aktualizowany przez Microsoft.")
            : pick("Microsoft ne met plus à jour cette version. Installez la plus récente.", "Microsoft no longer updates this version. Install the latest one.", "Microsoft ya no actualiza esta versión. Instala la más reciente.", "Microsoft aktualisiert diese Version nicht mehr. Installiere die neueste.", "Microsoft nie aktualizuje już tej wersji. Zainstaluj najnowszą."),
        ];
      default:
        return [
          pick("Intégrité de la mémoire", "Memory integrity", "Integridad de memoria", "Speicherintegrität", "Integralność pamięci"),
          value === "off"
            ? pick("Désactivée : un peu plus d'images, mais Windows est moins protégé.", "Off: slightly more frames, but Windows is less protected.", "Desactivada: algo más de fotogramas, pero Windows está menos protegido.", "Aus: etwas mehr Bilder, aber Windows ist weniger geschützt.", "Wyłączona: trochę więcej klatek, ale Windows jest słabiej chroniony.")
            : value === "on_vanguard"
              ? pick("Activée. Laissez-la : Vanguard (Valorant, LoL) peut refuser de démarrer sans elle.", "On. Leave it: Vanguard (Valorant, LoL) may refuse to start without it.", "Activada. Déjala: Vanguard (Valorant, LoL) puede negarse a arrancar sin ella.", "An. So lassen: Vanguard (Valorant, LoL) startet ohne sie eventuell nicht.", "Włączona. Zostaw: Vanguard (Valorant, LoL) może bez niej nie wystartować.")
              : pick("Activée : protège Windows, pour quelques images de moins dans certains jeux. Conseillé de la garder.", "On: protects Windows, for slightly fewer frames in some games. Best kept on.", "Activada: protege Windows a cambio de algún fotograma en ciertos juegos. Mejor dejarla.", "An: schützt Windows, kostet in manchen Spielen etwas Leistung. Besser anlassen.", "Włączona: chroni Windows kosztem kilku klatek w niektórych grach. Lepiej zostawić."),
        ];
    }
  };

  const judged = items.filter((i) => i.state !== "info");
  const good = judged.filter((i) => i.state === "ok").length;
  const shown = showAll ? items : items.filter((i) => i.state === "warn");

  return (
    <div className="rounded-2xl bg-white/[0.03] overflow-hidden">
      <div className="px-5 py-4 flex items-center justify-between gap-4">
        <div>
          <div className="text-sm font-medium text-white">
            {pick("Santé Gaming", "Gaming health", "Salud gaming", "Gaming-Zustand", "Kondycja do gier")}
          </div>
          <div className="text-xs text-white/45 mt-0.5">
            {pick(
              `${good} points sur ${judged.length} en ordre. Kuro ne change rien ici.`,
              `${good} of ${judged.length} checks fine. Kuro changes nothing here.`,
              `${good} de ${judged.length} puntos en orden. Kuro no cambia nada aquí.`,
              `${good} von ${judged.length} Punkten in Ordnung. Kuro ändert hier nichts.`,
              `${good} z ${judged.length} punktów w porządku. Kuro niczego tu nie zmienia.`
            )}
          </div>
        </div>
        <button
          type="button"
          aria-expanded={showAll}
          onClick={() => setShowAll((v) => !v)}
          className="shrink-0 h-8 px-3.5 rounded-full text-xs font-medium text-white/70 hover:text-white hover:bg-white/[0.08] transition"
        >
          {showAll ? pick("Réduire", "Show less", "Mostrar menos", "Weniger", "Mniej") : pick("Tout voir", "Show all", "Ver todo", "Alle zeigen", "Pokaż wszystko")}
        </button>
      </div>
      {shown.map((i) => {
        const [title, text] = words(i);
        const StateIcon = i.state === "ok" ? Check : i.state === "warn" ? AlertTriangle : Info;
        const hasPage = i.state !== "ok" && !["ram", "recorders", "platform_clock"].includes(i.id);
        return (
          <div key={i.id} className="px-5 py-3 flex items-center gap-4 border-t border-white/[0.06]">
            <StateIcon className={`w-4 h-4 shrink-0 ${i.state === "warn" ? "text-amber-300" : "text-white/40"}`} />
            <div className="min-w-0 flex-1">
              <div className="text-sm text-white/90">{title}</div>
              <div className="text-xs text-white/45 mt-0.5 select-text">{text}</div>
            </div>
            {hasPage && (
              <button
                type="button"
                onClick={() => void api.openHealthPage(i.id).catch(() => {})}
                className="shrink-0 h-8 px-3.5 rounded-full bg-white/[0.08] hover:bg-white/[0.14] text-xs font-semibold text-white transition"
              >
                {pick("Ouvrir dans Windows", "Open in Windows", "Abrir en Windows", "In Windows öffnen", "Otwórz w Windows")}
              </button>
            )}
          </div>
        );
      })}
    </div>
  );
}
