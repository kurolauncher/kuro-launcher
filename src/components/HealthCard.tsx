import { useState } from "react";
import { AlertTriangle, Check, Info } from "./icons";
import { api, type HealthItem } from "../lib/tauri";
import { useI18n } from "../lib/i18n";

/** Lines Kuro can put right itself. */
const FIXABLE = ["game_mode", "windowed", "background_recording"];
/** Lines with no Windows page to open. */
const NO_PAGE = ["ram", "recorders", "platform_clock", "uptime", "one_stick", "ram_speed", "slow_disk", "wifi", "gpu_power", "gpu_heat"];

/** What in Windows holds games back on this PC, line by line. */
export function HealthRows({ items, onFixed }: { items: HealthItem[]; onFixed: () => void }) {
  const { pick, locale } = useI18n();
  const [showAll, setShowAll] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const day = (iso: string) => new Date(`${iso}T12:00:00`).toLocaleDateString(locale, { day: "numeric", month: "long", year: "numeric" });
  const fix = (id: string) => {
    setError(null);
    api.fixGamingHealth(id).then(onFixed).catch((e) => setError(String(e)));
  };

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
      case "driver":
        return [
          pick(`Pilote graphique du ${day(b)}`, `Graphics driver from ${day(b)}`, `Controlador gráfico del ${day(b)}`, `Grafiktreiber vom ${day(b)}`, `Sterownik graficzny z ${day(b)}`),
          ok
            ? pick(`${a} : récent.`, `${a}: recent.`, `${a}: reciente.`, `${a}: aktuell.`, `${a}: aktualny.`)
            : pick(`${a} : plus de 6 mois. Les jeux récents comptent sur les nouveaux pilotes.`, `${a}: over 6 months old. Recent games rely on new drivers.`, `${a}: más de 6 meses. Los juegos recientes cuentan con los controladores nuevos.`, `${a}: über 6 Monate alt. Neue Spiele setzen auf neue Treiber.`, `${a}: ma ponad 6 miesięcy. Nowe gry liczą na nowe sterowniki.`),
        ];
      case "gpu_power": {
        const app = value.split("/").slice(2).join("/");
        return [
          pick(`Carte graphique limitée à ${a} W sur ${b}`, `Graphics card held at ${a} W of ${b}`, `Gráfica limitada a ${a} W de ${b}`, `Grafikkarte auf ${a} von ${b} W begrenzt`, `Karta graficzna ograniczona do ${a} z ${b} W`),
          app
            ? pick(`Pendant votre dernière partie. Passez en mode Performance dans ${app}.`, `During your last game. Switch to Performance mode in ${app}.`, `En tu última partida. Cambia al modo Rendimiento en ${app}.`, `In deinem letzten Spiel. Wechsle in ${app} in den Leistungsmodus.`, `W ostatniej grze. Włącz tryb wydajności w ${app}.`)
            : pick("Pendant votre dernière partie. Activez « Mode Turbo en jeu » plus bas sur cette page.", "During your last game. Turn on \"Turbo mode in games\" further down this page.", "En tu última partida. Activa «Modo Turbo al jugar» más abajo.", "In deinem letzten Spiel. Aktiviere weiter unten „Turbo-Modus im Spiel“.", "W ostatniej grze. Włącz „Tryb Turbo w grze” niżej na tej stronie."),
        ];
      }
      case "gpu_heat":
        return [
          pick("Carte graphique trop chaude", "Graphics card too hot", "Gráfica demasiado caliente", "Grafikkarte zu heiß", "Karta graficzna zbyt gorąca"),
          pick(`La chaleur l'a ralentie ${value} % du temps dans votre dernière partie. Dégagez les aérations et enlevez la poussière.`, `Heat slowed it down ${value}% of the time in your last game. Clear the vents and clean out the dust.`, `El calor la frenó el ${value} % del tiempo en tu última partida. Despeja las rejillas y limpia el polvo.`, `Hitze hat sie in deinem letzten Spiel ${value} % der Zeit gebremst. Halte die Lüftung frei und entferne Staub.`, `Ciepło spowalniało ją przez ${value}% czasu w ostatniej grze. Odsłoń wentylację i usuń kurz.`),
        ];
      case "nvidia_app":
        return [
          pick("Réglage automatique de la carte graphique", "Automatic graphics card tuning", "Ajuste automático de la gráfica", "Automatische Grafikkarten-Optimierung", "Automatyczne dostrajanie karty"),
          pick("L'appli NVIDIA teste votre carte et peut gagner quelques images : Système → Performances.", "The NVIDIA app tests your card and can gain a few frames: System → Performance.", "La app de NVIDIA prueba tu gráfica y puede ganar algunos fotogramas: Sistema → Rendimiento.", "Die NVIDIA App testet deine Karte und kann ein paar Bilder gewinnen: System → Leistung.", "Aplikacja NVIDIA testuje kartę i może dodać kilka klatek: System → Wydajność."),
        ];
      case "uptime":
        return [
          pick(`PC allumé depuis ${value} jours`, `PC on for ${value} days`, `PC encendido desde hace ${value} días`, `PC seit ${value} Tagen an`, `Komputer włączony od ${value} dni`),
          pick("Redémarrez-le avant de jouer : la mémoire repart à zéro. « Arrêter » ne suffit pas toujours.", "Restart it before playing: memory starts fresh. \"Shut down\" isn't always enough.", "Reinícialo antes de jugar: la memoria empieza de cero. «Apagar» no siempre basta.", "Starte ihn vor dem Spielen neu: Der Speicher wird frei. „Herunterfahren“ reicht nicht immer.", "Uruchom go ponownie przed grą: pamięć się zwolni. „Zamknij” nie zawsze wystarcza."),
        ];
      case "one_stick":
        return [
          pick("Une seule barrette de mémoire", "Only one memory stick", "Un solo módulo de memoria", "Nur ein Speicherriegel", "Tylko jedna kość pamięci"),
          pick("Deux barrettes identiques évitent des saccades dans les jeux qui chargent le processeur.", "Two matching sticks avoid stutter in games that load the processor.", "Dos módulos iguales evitan tirones en juegos que cargan el procesador.", "Zwei gleiche Riegel vermeiden Ruckler in prozessorlastigen Spielen.", "Dwie takie same kości ograniczają przycięcia w grach obciążających procesor."),
        ];
      case "ram_speed":
        return [
          pick(`Mémoire à ${a} au lieu de ${b} MT/s`, `Memory at ${a} instead of ${b} MT/s`, `Memoria a ${a} en vez de ${b} MT/s`, `Speicher mit ${a} statt ${b} MT/s`, `Pamięć ${a} zamiast ${b} MT/s`),
          pick("Activez le profil XMP ou EXPO dans le BIOS de la carte mère.", "Turn on the XMP or EXPO profile in the motherboard's BIOS.", "Activa el perfil XMP o EXPO en la BIOS de la placa.", "Aktiviere das XMP- oder EXPO-Profil im BIOS.", "Włącz profil XMP lub EXPO w BIOS-ie płyty głównej."),
        ];
      case "slow_disk":
        return [
          pick(`${b} jeux sur un disque dur (${a})`, `${b} games on a hard drive (${a})`, `${b} juegos en un disco duro (${a})`, `${b} Spiele auf einer Festplatte (${a})`, `Gry na dysku twardym (${a}): ${b}`),
          pick("Déplacez ceux que vous jouez vers un SSD : chargements plus courts et moins de saccades.", "Move the ones you play to an SSD: shorter loading and less stutter.", "Mueve los que juegas a un SSD: cargas más cortas y menos tirones.", "Verschiebe deine aktuellen Spiele auf eine SSD: kürzere Ladezeiten, weniger Ruckler.", "Przenieś te, w które grasz, na SSD: krótsze wczytywanie i mniej przycięć."),
        ];
      case "background_recording":
        return [
          pick("Windows enregistre vos jeux en continu", "Windows records your games non-stop", "Windows graba tus juegos sin parar", "Windows nimmt deine Spiele ständig auf", "Windows stale nagrywa twoje gry"),
          pick("En double avec les clips de Kuro : deux enregistrements coûtent des images.", "Twice the work with Kuro's clips: two recordings cost frames.", "Duplicado con los clips de Kuro: dos grabaciones cuestan fotogramas.", "Doppelt zu Kuros Clips: Zwei Aufnahmen kosten Bilder.", "Dubluje klipy Kuro: dwa nagrania kosztują klatki."),
        ];
      case "power_saver":
        return [
          pick("Mode économie d'énergie", "Power saver plan", "Plan de ahorro de energía", "Energiesparmodus", "Tryb oszczędzania energii"),
          pick("Le processeur est bridé. Passez en mode Équilibré.", "The processor is held back. Switch to Balanced.", "El procesador va limitado. Cambia a Equilibrado.", "Der Prozessor ist gedrosselt. Wechsle zu Ausbalanciert.", "Procesor jest ograniczony. Przełącz na Zrównoważony."),
        ];
      case "wifi":
        return [
          pick("Connecté en Wi-Fi", "On Wi-Fi", "Conectado por Wi-Fi", "Über WLAN verbunden", "Połączenie przez Wi-Fi"),
          pick("Un câble réseau évite les pics de ping en ligne.", "A network cable avoids ping spikes online.", "Un cable de red evita picos de ping en línea.", "Ein Netzwerkkabel vermeidet Ping-Spitzen.", "Kabel sieciowy zapobiega skokom pingu."),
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

  const shown = showAll ? items : items.filter((i) => i.state === "warn");

  return (
    <div>
      {shown.map((i) => {
        const [title, text] = words(i);
        const StateIcon = i.state === "ok" ? Check : i.state === "warn" ? AlertTriangle : Info;
        const canFix = i.state === "warn" && FIXABLE.includes(i.id);
        const hasPage = i.state !== "ok" && !canFix && !NO_PAGE.includes(i.id);
        return (
          <div key={i.id} className="px-5 py-3 flex items-center gap-4 border-t border-white/[0.06]">
            <StateIcon className={`w-4 h-4 shrink-0 ${i.state === "warn" ? "text-amber-300" : "text-white/40"}`} />
            <div className="min-w-0 flex-1">
              <div className="text-sm text-white/90">{title}</div>
              <div className="text-xs text-white/45 mt-0.5 select-text">{text}</div>
            </div>
            {canFix && (
              <button
                type="button"
                onClick={() => fix(i.id)}
                className="shrink-0 h-8 px-3.5 rounded-full bg-white text-zinc-950 text-xs font-semibold hover:bg-zinc-200 transition"
              >
                {pick("Corriger", "Fix", "Corregir", "Beheben", "Napraw")}
              </button>
            )}
            {hasPage && (
              <button
                type="button"
                onClick={() => void api.openHealthPage(i.id).catch(() => {})}
                className="shrink-0 h-8 px-3.5 rounded-full bg-white/[0.08] hover:bg-white/[0.14] text-xs font-semibold text-white transition"
              >
                {i.id === "driver"
                  ? pick("Voir les pilotes", "See drivers", "Ver controladores", "Treiber ansehen", "Zobacz sterowniki")
                  : i.id === "nvidia_app"
                  ? pick("Ouvrir l'appli NVIDIA", "Open the NVIDIA app", "Abrir la app de NVIDIA", "NVIDIA App öffnen", "Otwórz aplikację NVIDIA")
                  : pick("Ouvrir dans Windows", "Open in Windows", "Abrir en Windows", "In Windows öffnen", "Otwórz w Windows")}
              </button>
            )}
          </div>
        );
      })}
      {error && <p className="px-5 py-2 text-xs text-red-300">{error}</p>}
      <div className="px-5 py-2 border-t border-white/[0.06]">
        <button type="button" aria-expanded={showAll} onClick={() => setShowAll((v) => !v)} className="h-8 text-xs font-medium text-white/55 hover:text-white transition">
          {showAll
            ? pick("Masquer le reste", "Hide the rest", "Ocultar el resto", "Rest ausblenden", "Ukryj resztę")
            : pick(`Voir le reste (${items.length - shown.length})`, `Show the rest (${items.length - shown.length})`, `Ver el resto (${items.length - shown.length})`, `Rest zeigen (${items.length - shown.length})`, `Pokaż resztę (${items.length - shown.length})`)}
        </button>
      </div>
    </div>
  );
}
