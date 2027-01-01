import { useEffect, useRef, useState, type ReactNode } from "react";
import { Check, ChevronDown, Gamepad2, LayoutGrid, Loader2, RotateCcw, Search, SlidersHorizontal, Timer } from "./icons";
import { api, type AppKind, type AppScan, type CloseResult, type GameTips, type HealthItem, type RunningApp, type StartupApp } from "../lib/tauri";
import { getActiveLanguage, LOCALE_BY_LANG, useI18n } from "../lib/i18n";
import { askConfirm } from "./ConfirmDialog";
import { CorbelSwitch } from "./CorbelSwitch";
import { Fold } from "./Fold";
import { GameTipsList, readGoals, toChange } from "./GameTipsList";
import { HealthRows } from "./HealthCard";

interface Found {
  scan: AppScan | null;
  health: HealthItem[] | null;
  games: GameTips[] | null;
}

/** Kept while Kuro is open: leaving the page doesn't lose the scan. */
let last: Found | null = null;

const PRIMARY = "inline-flex items-center justify-center gap-1.5 h-9 px-4 rounded-full bg-white text-zinc-950 font-semibold text-xs hover:bg-zinc-200 transition disabled:opacity-40";
const QUIET = "inline-flex items-center gap-1.5 h-8 px-3.5 rounded-full text-xs font-medium text-white/70 hover:text-white hover:bg-white/[0.08] transition disabled:opacity-50";
const ROW = "px-5 py-3 flex items-center gap-4 border-t border-white/[0.06]";

type Pick = ReturnType<typeof useI18n>["pick"];

const memory = (mb: number, pick: Pick) =>
  mb >= 1024 ? `${(mb / 1024).toLocaleString(LOCALE_BY_LANG[getActiveLanguage()], { maximumFractionDigits: 1 })} ${pick("Go", "GB", "GB", "GB", "GB")}` : `${mb} ${pick("Mo", "MB", "MB", "MB", "MB")}`;

const peripheral = (pick: Pick) =>
  pick("À garder si vos touches, votre DPI ou vos lumières en dépendent.", "Keep it if your keys, DPI or lights depend on it.", "Consérvala si tus teclas, DPI o luces dependen de ella.", "Behalten, wenn Tasten, DPI oder Licht davon abhängen.", "Zostaw, jeśli zależą od niej klawisze, DPI lub podświetlenie.");

const stranger = (maker: string, pick: Pick) => {
  const company = maker.replace(/\.$/, "");
  return company
    ? pick(`De ${company}. Kuro ne la connaît pas : à vous de voir.`, `By ${company}. Kuro doesn't know it: up to you.`, `De ${company}. Kuro no la conoce: tú decides.`, `Von ${company}. Kuro kennt sie nicht: deine Entscheidung.`, `Od ${company}. Kuro jej nie zna: decyzja należy do ciebie.`)
    : pick("Kuro ne la connaît pas : à vous de voir.", "Kuro doesn't know it: up to you.", "Kuro no la conoce: tú decides.", "Kuro kennt sie nicht: deine Entscheidung.", "Kuro jej nie zna: decyzja należy do ciebie.");
};

/** What an open app costs, or what is lost by closing it. */
function whyClose(app: RunningApp, pick: Pick): string {
  const words: Record<AppKind, string> = {
    browser: pick("Garde de la mémoire même réduit. Vos onglets reviennent avec « Rouvrir ».", "Holds memory even when minimized. Your tabs come back with \"Reopen\".", "Ocupa memoria incluso minimizado. Tus pestañas vuelven con «Reabrir».", "Belegt Speicher auch minimiert. Deine Tabs kommen mit „Wieder öffnen“ zurück.", "Zajmuje pamięć nawet zminimalizowana. Karty wrócą po „Otwórz ponownie”."),
    launcher: pick("Se rouvre tout seul quand un de ses jeux en a besoin.", "Opens again by itself when one of its games needs it.", "Se abre solo cuando uno de sus juegos lo necesita.", "Öffnet sich von selbst, wenn ein Spiel ihn braucht.", "Otworzy się sam, gdy gra będzie go potrzebować."),
    cloud: pick("Vos fichiers ne se synchronisent plus tant qu'elle est fermée.", "Your files stop syncing while it is closed.", "Tus archivos no se sincronizan mientras esté cerrada.", "Solange sie zu ist, werden Dateien nicht synchronisiert.", "Gdy jest zamknięta, pliki się nie synchronizują."),
    updater: pick("Attend seulement des mises à jour.", "Only waits for updates.", "Solo espera actualizaciones.", "Wartet nur auf Updates.", "Czeka tylko na aktualizacje."),
    peripheral: peripheral(pick),
    recorder: app.advice === "off"
      ? pick("Enregistre vos parties, en double avec les clips de Kuro.", "Records your games, on top of Kuro's clips.", "Graba tus partidas, además de los clips de Kuro.", "Nimmt deine Spiele doppelt zu Kuros Clips auf.", "Nagrywa gry, dublując klipy Kuro.")
      : pick("Enregistre vos parties.", "Records your games.", "Graba tus partidas.", "Nimmt deine Spiele auf.", "Nagrywa twoje gry."),
    wallpaper: pick("Fond d'écran animé : il utilise la carte graphique.", "Animated wallpaper: it uses the graphics card.", "Fondo animado: usa la tarjeta gráfica.", "Animierter Hintergrund: nutzt die Grafikkarte.", "Animowana tapeta: używa karty graficznej."),
    chat: pick("Fermée, elle ne vous prévient plus de vos messages.", "Once closed, it no longer alerts you to messages.", "Cerrada, ya no te avisa de tus mensajes.", "Geschlossen meldet sie keine Nachrichten mehr.", "Zamknięta nie powiadomi o wiadomościach."),
    music: pick("À garder si vous jouez en musique.", "Keep it if you play with music.", "Consérvala si juegas con música.", "Behalten, wenn du mit Musik spielst.", "Zostaw, jeśli grasz przy muzyce."),
    assistant: pick("Assistant IA : fermez-le si rien n'est en cours.", "AI assistant: close it if nothing is running.", "Asistente de IA: ciérralo si no hay nada en curso.", "KI-Assistent: schließen, wenn nichts läuft.", "Asystent AI: zamknij, jeśli nic nie trwa."),
    optimizer: pick("Fait le même travail que le boost de Kuro.", "Does the same job as Kuro's boost.", "Hace lo mismo que el boost de Kuro.", "Macht dasselbe wie Kuros Boost.", "Robi to samo co boost Kuro."),
    phone: pick("Relie votre téléphone au PC.", "Links your phone to the PC.", "Conecta tu teléfono con el PC.", "Verbindet dein Handy mit dem PC.", "Łączy telefon z komputerem."),
    tool: pick("Outil de travail, inutile en jeu.", "Work tool, no use while playing.", "Herramienta de trabajo, inútil al jugar.", "Arbeitswerkzeug, beim Spielen unnötig.", "Narzędzie do pracy, zbędne w grze."),
    essential: "",
    unknown: stranger(app.company, pick),
  };
  return words[app.kind];
}

/** What changes when an app no longer starts with Windows. */
function whyStartup(app: StartupApp, pick: Pick): string {
  if (app.missing) return pick("Son programme n'existe plus : reste d'une désinstallation.", "Its program is gone: left behind by an uninstall.", "Su programa ya no existe: resto de una desinstalación.", "Das Programm fehlt: Rest einer Deinstallation.", "Programu już nie ma: pozostałość po odinstalowaniu.");
  const onDemand = pick("S'ouvre d'un clic quand vous en avez besoin.", "Opens with one click when you need it.", "Se abre con un clic cuando la necesites.", "Öffnet sich mit einem Klick, wenn du sie brauchst.", "Otworzysz ją jednym kliknięciem, gdy będzie potrzebna.");
  const words: Record<AppKind, string> = {
    browser: pick("Se prépare en avance pour s'ouvrir plus vite. Marche très bien sans.", "Preloads itself to open faster. Works just as well without.", "Se precarga para abrirse antes. Funciona igual sin ello.", "Lädt sich vor, um schneller zu starten. Geht auch gut ohne.", "Ładuje się z wyprzedzeniem. Działa równie dobrze bez tego."),
    launcher: pick("Kuro l'ouvre quand vous lancez un de ses jeux.", "Kuro opens it when you start one of its games.", "Kuro lo abre cuando inicias uno de sus juegos.", "Kuro öffnet ihn, wenn du eines seiner Spiele startest.", "Kuro otworzy go, gdy uruchomisz jego grę."),
    cloud: pick("Sans elle, vos fichiers se synchronisent seulement une fois l'appli ouverte.", "Without it, files only sync once you open the app.", "Sin ella, los archivos solo se sincronizan al abrir la app.", "Ohne sie werden Dateien erst nach dem Öffnen synchronisiert.", "Bez niej pliki zsynchronizują się dopiero po otwarciu aplikacji."),
    updater: pick("Attend seulement des mises à jour : elles se font aussi à l'ouverture de l'appli.", "Only waits for updates: they also happen when you open the app.", "Solo espera actualizaciones: también se hacen al abrir la app.", "Wartet nur auf Updates: Die kommen auch beim Öffnen der App.", "Czeka tylko na aktualizacje: wykonają się też po otwarciu aplikacji."),
    peripheral: peripheral(pick),
    recorder: pick("Fait doublon avec les clips de Kuro.", "Duplicates Kuro's clips.", "Duplica los clips de Kuro.", "Doppelt zu Kuros Clips.", "Dubluje klipy Kuro."),
    wallpaper: pick("Sans elle, le fond animé ne revient qu'à l'ouverture de l'appli.", "Without it, the wallpaper only returns when you open the app.", "Sin ella, el fondo solo vuelve al abrir la app.", "Ohne sie kommt der Hintergrund erst nach dem Öffnen zurück.", "Bez niej tapeta wróci dopiero po otwarciu aplikacji."),
    chat: pick("Sans elle, pas de messages tant que l'appli est fermée.", "Without it, no messages until you open the app.", "Sin ella, no hay mensajes hasta abrir la app.", "Ohne sie keine Nachrichten, bis du die App öffnest.", "Bez niej brak wiadomości do czasu otwarcia aplikacji."),
    music: onDemand,
    assistant: onDemand,
    optimizer: pick("Fait le même travail que le boost de Kuro.", "Does the same job as Kuro's boost.", "Hace lo mismo que el boost de Kuro.", "Macht dasselbe wie Kuros Boost.", "Robi to samo co boost Kuro."),
    phone: onDemand,
    tool: onDemand,
    essential: pick("Son, carte graphique, sécurité ou Windows : à garder.", "Sound, graphics, security or Windows: keep it.", "Sonido, gráfica, seguridad o Windows: consérvala.", "Ton, Grafik, Sicherheit oder Windows: behalten.", "Dźwięk, grafika, bezpieczeństwo lub Windows: zostaw."),
    unknown: stranger(app.company, pick),
  };
  return words[app.kind];
}

/** The few apps Windows itself names differently in each language. */
function appName(label: string, pick: Pick): string {
  if (label === "Phone Link") return pick("Mobile connecté", "Phone Link", "Enlace Móvil", "Smartphone-Link", "Łącze z telefonem");
  if (label === "Windows Security") return pick("Sécurité Windows", "Windows Security", "Seguridad de Windows", "Windows-Sicherheit", "Zabezpieczenia Windows");
  return label;
}

const names = (labels: string[]) => [...new Set(labels)].join(", ");

function MoreButton({ open, count, onClick }: { open: boolean; count: number; onClick: () => void }) {
  const { pick } = useI18n();
  return (
    <div className="px-5 py-2 border-t border-white/[0.06]">
      <button type="button" aria-expanded={open} onClick={onClick} className="h-8 text-xs font-medium text-white/55 hover:text-white transition">
        {open
          ? pick("Masquer le reste", "Hide the rest", "Ocultar el resto", "Rest ausblenden", "Ukryj resztę")
          : pick(`Voir le reste (${count})`, `Show the rest (${count})`, `Ver el resto (${count})`, `Rest zeigen (${count})`, `Pokaż resztę (${count})`)}
      </button>
    </div>
  );
}

/** Apps open now: the player ticks, confirms, and Kuro asks them to quit. */
function OpenApps({ scan, rescan }: { scan: AppScan; rescan: () => Promise<void> }) {
  const { pick } = useI18n();
  // Ticked for the player: what is useless and not being used.
  const [chosen, setChosen] = useState(() => new Set(scan.apps.filter((a) => a.advice === "off" && !a.window).map((a) => a.key)));
  const [more, setMore] = useState(false);
  const [busy, setBusy] = useState(false);
  const [results, setResults] = useState<CloseResult[] | null>(null);
  const [always, setAlways] = useState(scan.before_game);

  // After closing some: the ticks of the others stay as they were.
  useEffect(() => {
    setChosen((old) => new Set(scan.apps.map((a) => a.key).filter((key) => old.has(key))));
  }, [scan]);

  const main = scan.apps.filter((a) => a.kind !== "unknown");
  const unknown = scan.apps.filter((a) => a.kind === "unknown");
  const picked = scan.apps.filter((a) => chosen.has(a.key));
  const freed = picked.reduce((sum, a) => sum + a.ram_mb, 0);
  const label = (key: string) => scan.apps.find((a) => a.key === key)?.label ?? appName(key.split("\\").pop() ?? key, pick);

  const toggle = (key: string) =>
    setChosen((old) => {
      const next = new Set(old);
      if (!next.delete(key)) next.add(key);
      return next;
    });

  const close = async () => {
    const ok = await askConfirm({
      title: pick("Fermer ces applis ?", "Close these apps?", "¿Cerrar estas apps?", "Diese Apps schließen?", "Zamknąć te aplikacje?"),
      text: `${names(picked.map((a) => a.label))}. ${pick(
        "Enregistrez d'abord ce que vous avez en cours : Kuro leur demande de se fermer, comme quand Windows s'éteint.",
        "Save your work first: Kuro asks them to quit, as when Windows shuts down.",
        "Guarda antes lo que tengas a medias: Kuro les pide que se cierren, como al apagar Windows.",
        "Speichere zuerst deine Arbeit: Kuro bittet sie, sich zu beenden, wie beim Herunterfahren.",
        "Najpierw zapisz swoją pracę: Kuro poprosi je o zamknięcie, jak przy wyłączaniu Windows."
      )}`,
      action: pick("Fermer", "Close", "Cerrar", "Schließen", "Zamknij"),
    });
    if (ok) await send(picked.map((a) => a.key), false);
  };

  const send = async (keys: string[], force: boolean) => {
    setBusy(true);
    try {
      const done = (await api.closeApps(keys, force)).map((r) => ({ ...r, label: appName(r.label, pick) }));
      setResults((old) => (force ? [...(old ?? []).filter((r) => r.closed), ...done] : done));
      await rescan();
    } finally {
      setBusy(false);
    }
  };

  const forceClose = async () => {
    const ok = await askConfirm({
      title: pick("Forcer la fermeture ?", "Force them to close?", "¿Forzar el cierre?", "Schließen erzwingen?", "Wymusić zamknięcie?"),
      text: `${names(refused.map((r) => r.label))}. ${pick(
        "Ce qui n'y est pas enregistré sera perdu.",
        "Anything not saved in them will be lost.",
        "Se perderá lo que no esté guardado.",
        "Nicht Gespeichertes geht verloren.",
        "Niezapisane dane przepadną."
      )}`,
      action: pick("Forcer", "Force", "Forzar", "Erzwingen", "Wymuś"),
      danger: true,
    });
    if (ok) await send(refused.map((r) => r.key), true);
  };

  const reopen = async () => {
    setBusy(true);
    setResults(null);
    await api.reopenApps().catch(() => []);
    // The time for them to show up.
    await new Promise((done) => window.setTimeout(done, 3000));
    await rescan().catch(() => {});
    setBusy(false);
  };

  const setBefore = (keys: string[]) => {
    const old = always;
    setAlways(keys);
    api.setCloseBeforeGame(keys).catch(() => setAlways(old));
  };

  const row = (a: RunningApp) => {
    const on = chosen.has(a.key);
    return (
      <button key={a.key} type="button" role="checkbox" aria-checked={on} onClick={() => toggle(a.key)} className={`${ROW} w-full text-left hover:bg-white/[0.03] transition`}>
        <span className={`w-5 h-5 rounded-md flex items-center justify-center shrink-0 transition ${on ? "bg-white text-zinc-950" : "bg-white/[0.1] text-transparent"}`}>
          <Check className="w-3.5 h-3.5" />
        </span>
        <span className="min-w-0 flex-1">
          <span className="block text-sm text-white/90">{a.label}</span>
          <span className="block text-xs text-white/45 mt-0.5">
            {a.window && `${pick("Une fenêtre est ouverte.", "It has a window open.", "Tiene una ventana abierta.", "Ein Fenster ist offen.", "Ma otwarte okno.")} `}
            {whyClose(a, pick)}
          </span>
        </span>
        <span className="shrink-0 text-right text-xs text-white/60 tabular-nums">
          {memory(a.ram_mb, pick)}
          {a.cpu >= 1 && <span className="block text-white/40">{Math.round(a.cpu)} % {pick("proc.", "CPU", "CPU", "CPU", "CPU")}</span>}
        </span>
      </button>
    );
  };

  const refused = results?.filter((r) => !r.closed) ?? [];
  const closed = results?.filter((r) => r.closed) ?? [];
  const beforeTitle = pick("Le refaire avant chaque partie", "Do it before every game", "Hacerlo antes de cada partida", "Vor jedem Spiel wiederholen", "Rób to przed każdą grą");

  return (
    <div>
      {main.map(row)}
      {more && unknown.map(row)}
      {unknown.length > 0 && <MoreButton open={more} count={unknown.length} onClick={() => setMore((v) => !v)} />}
      {scan.apps.length === 0 && (
        <p className={`${ROW} text-sm text-white/70`}>{pick("Rien à fermer.", "Nothing to close.", "Nada que cerrar.", "Nichts zu schließen.", "Nic do zamknięcia.")}</p>
      )}
      {results && (
        <div className="px-5 py-3 border-t border-white/[0.06] flex items-center justify-between gap-4 text-xs text-white/70" role="status">
          <span>
          {closed.length > 0 && `${pick("Fermé", "Closed", "Cerrado", "Geschlossen", "Zamknięto")} : ${names(closed.map((r) => r.label))}. `}
          {refused.length > 0 && `${pick("Encore ouvert", "Still open", "Sigue abierto", "Noch offen", "Nadal otwarte")} : ${names(refused.map((r) => r.label))}.`}
          </span>
          {refused.length > 0 && (
            <button type="button" disabled={busy} onClick={() => void forceClose()} className={`${QUIET} shrink-0`}>
              {pick("Forcer la fermeture", "Force close", "Forzar cierre", "Schließen erzwingen", "Wymuś zamknięcie")}
            </button>
          )}
        </div>
      )}
      <div className="px-5 py-3 border-t border-white/[0.06] flex flex-wrap items-center justify-between gap-3">
        <span className="text-xs text-white/45">
          {pick(`${scan.spared} autres programmes laissés tranquilles : Windows, son, pilotes, anti-triche, jeux.`, `${scan.spared} other programs left alone: Windows, sound, drivers, anti-cheat, games.`, `${scan.spared} programas más sin tocar: Windows, sonido, controladores, antitrampas, juegos.`, `${scan.spared} weitere Programme bleiben unberührt: Windows, Ton, Treiber, Anti-Cheat, Spiele.`, `Pozostałe programy (${scan.spared}) nietknięte: Windows, dźwięk, sterowniki, anti-cheat, gry.`)}
        </span>
        <div className="flex items-center gap-2">
          {scan.closed.length > 0 && (
            <button type="button" disabled={busy} title={names(scan.closed)} onClick={() => void reopen()} className={QUIET}>
              <RotateCcw className="w-3.5 h-3.5" />
              {pick("Rouvrir", "Reopen", "Reabrir", "Wieder öffnen", "Otwórz ponownie")}
            </button>
          )}
          <button type="button" disabled={busy || picked.length === 0} onClick={() => void close()} className={PRIMARY}>
            {busy && <Loader2 className="w-3.5 h-3.5 animate-spin" />}
            {pick("Fermer la sélection", "Close selected", "Cerrar la selección", "Auswahl schließen", "Zamknij wybrane")}
            {picked.length > 0 && ` · ${memory(freed, pick)}`}
          </button>
        </div>
      </div>
      <div className={`${ROW} justify-between`}>
        <div className="min-w-0">
          <div className="text-sm text-white/90">{beforeTitle}</div>
          <div className="text-xs text-white/45 mt-0.5">
            {always.length > 0
              ? `${names(always.map(label))}. ${pick("Rouvert après la partie.", "Reopened after the game.", "Se reabre después de la partida.", "Danach wieder geöffnet.", "Otwierane ponownie po grze.")}`
              : pick("Kuro ferme la sélection quand vous lancez un jeu, et rouvre tout après.", "Kuro closes the selection when you start a game, and reopens it all after.", "Kuro cierra la selección al iniciar un juego y lo reabre todo después.", "Kuro schließt die Auswahl beim Spielstart und öffnet danach alles wieder.", "Kuro zamyka wybrane przy starcie gry i otwiera je po niej.")}
          </div>
        </div>
        <CorbelSwitch on={always.length > 0} label={beforeTitle} onChange={(on) => setBefore(on ? [...new Set([...chosen, ...closed.map((r) => r.key)])] : [])} />
      </div>
    </div>
  );
}

/** Apps that start with Windows: each has its switch, as in the Task Manager. */
function StartupApps({ scan, onChange }: { scan: AppScan; onChange: (startup: StartupApp[]) => void }) {
  const { pick } = useI18n();
  const [more, setMore] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const on = scan.startup.filter((s) => s.enabled && s.advice !== "keep");
  const rest = scan.startup.filter((s) => !on.includes(s));
  const useless = on.filter((s) => s.advice === "off" && !s.locked);

  const set = async (apps: StartupApp[], enabled: boolean) => {
    setError(null);
    const done = new Set<string>();
    for (const s of apps) {
      try {
        await api.setStartupApp(s.id, enabled);
        done.add(s.id);
      } catch (e) {
        setError(String(e));
      }
    }
    onChange(scan.startup.map((s) => (done.has(s.id) ? { ...s, enabled } : s)));
  };

  const offAll = async () => {
    const ok = await askConfirm({
      title: pick("Ne plus les ouvrir au démarrage ?", "Stop opening these at startup?", "¿Dejar de abrirlas al inicio?", "Nicht mehr automatisch starten?", "Nie otwierać ich przy starcie?"),
      text: `${names(useless.map((s) => s.label))}. ${pick("Elles restent installées, et vous pouvez les réactiver ici.", "They stay installed, and you can turn them back on here.", "Siguen instaladas y puedes reactivarlas aquí.", "Sie bleiben installiert und lassen sich hier wieder aktivieren.", "Pozostaną zainstalowane i można je tu włączyć ponownie.")}`,
      action: pick("Désactiver", "Turn off", "Desactivar", "Deaktivieren", "Wyłącz"),
    });
    if (!ok) return;
    setBusy(true);
    await set(useless, false);
    setBusy(false);
  };

  const row = (s: StartupApp) => (
    <div key={s.id} className={ROW}>
      <div className="min-w-0 flex-1">
        <div className="text-sm text-white/90">{s.label}</div>
        <div className="text-xs text-white/45 mt-0.5">
          {whyStartup(s, pick)}
          {s.enabled && s.ram_mb !== null && ` ${pick("Ouverte en ce moment", "Open right now", "Abierta ahora", "Gerade offen", "Teraz otwarta")} : ${memory(s.ram_mb, pick)}.`}
        </div>
      </div>
      {s.locked ? (
        <button type="button" onClick={() => void api.openStartupPage().catch(() => {})} className="shrink-0 h-8 px-3.5 rounded-full bg-white/[0.08] hover:bg-white/[0.14] text-xs font-semibold text-white transition">
          {pick("Ouvrir dans Windows", "Open in Windows", "Abrir en Windows", "In Windows öffnen", "Otwórz w Windows")}
        </button>
      ) : (
        <CorbelSwitch on={s.enabled} label={s.label} onChange={(next) => void set([s], next)} />
      )}
    </div>
  );

  return (
    <div>
      {useless.length > 0 && (
        <div className={`${ROW} justify-between`}>
          <span className="text-xs text-white/60">
            {pick("Ces applis ralentissent l'allumage et restent ouvertes pour rien.", "These apps slow down startup and stay open for nothing.", "Estas apps ralentizan el arranque y siguen abiertas para nada.", "Diese Apps bremsen den Start und bleiben umsonst offen.", "Te aplikacje spowalniają start i niepotrzebnie pozostają otwarte.")}
          </span>
          <button type="button" disabled={busy} onClick={() => void offAll()} className={PRIMARY}>
            {busy && <Loader2 className="w-3.5 h-3.5 animate-spin" />}
            {pick(`Désactiver les inutiles (${useless.length})`, `Turn off useless ones (${useless.length})`, `Desactivar las inútiles (${useless.length})`, `Unnötige deaktivieren (${useless.length})`, `Wyłącz zbędne (${useless.length})`)}
          </button>
        </div>
      )}
      {on.map(row)}
      {error && <p className="px-5 py-2 text-xs text-red-300">{error}</p>}
      {more && rest.map(row)}
      {rest.length > 0 && <MoreButton open={more} count={rest.length} onClick={() => setMore((v) => !v)} />}
    </div>
  );
}

/** One line per game, its settings underneath once opened. */
function Games({ games, onChange }: { games: GameTips[]; onChange: (games: GameTips[]) => void }) {
  const { pick } = useI18n();
  const [open, setOpen] = useState<string | null>(null);
  const [more, setMore] = useState(false);
  const todo = games.filter((g) => toChange(g) > 0 || g.game_id === open);
  const rest = games.filter((g) => !todo.includes(g));

  const row = (g: GameTips) => {
    const count = toChange(g);
    const shown = open === g.game_id;
    return (
      <div key={g.game_id} className="border-t border-white/[0.06]">
        <button type="button" aria-expanded={shown} onClick={() => setOpen(shown ? null : g.game_id)} className="w-full px-5 py-3 flex items-center gap-4 text-left hover:bg-white/[0.03] transition">
          <span className="min-w-0 flex-1 text-sm text-white/90 truncate">{g.name}</span>
          <span className="shrink-0 text-xs text-white/55">
            {!g.read
              ? pick("Conseils", "Advice", "Consejos", "Tipps", "Porady")
              : count === 0
                ? pick("Bien réglé", "Well set up", "Bien ajustado", "Gut eingestellt", "Dobrze ustawiona")
                : pick(`${count} à changer`, `${count} to change`, `${count} por cambiar`, `${count} zu ändern`, `Do zmiany: ${count}`)}
          </span>
          <ChevronDown className={`w-4 h-4 text-white/50 shrink-0 transition-transform ${shown ? "rotate-180" : ""}`} />
        </button>
        {shown && (
          <div className="px-5 pb-4">
            <GameTipsList tips={g} onChange={(next) => onChange(games.map((x) => (x.game_id === next.game_id ? next : x)))} />
          </div>
        )}
      </div>
    );
  };

  if (games.length === 0) {
    return <p className={`${ROW} text-sm text-white/70`}>{pick("Aucun de vos jeux n'a encore de profil.", "None of your games has a profile yet.", "Ninguno de tus juegos tiene perfil todavía.", "Noch kein Profil für deine Spiele.", "Żadna z twoich gier nie ma jeszcze profilu.")}</p>;
  }
  return (
    <div>
      {todo.map(row)}
      {(more || todo.length === 0) && rest.map(row)}
      {todo.length > 0 && rest.length > 0 && <MoreButton open={more} count={rest.length} onClick={() => setMore((v) => !v)} />}
    </div>
  );
}

/** Settings → Boost: what on this PC holds games back, and the way to fix it. */
export function PcScan() {
  const { pick } = useI18n();
  const [found, setFound] = useState<Found | null>(last);
  const [busy, setBusy] = useState(false);
  const [open, setOpen] = useState<string | null>(null);
  const alive = useRef(true);

  const keep = (part: Partial<Found>) => {
    last = { scan: null, health: null, games: null, ...last, ...part };
    if (alive.current) setFound(last);
  };
  const loadApps = () =>
    api.scanApps().then((scan) => {
      const named = <T extends { label: string }>(list: T[]) => list.map((a) => ({ ...a, label: appName(a.label, pick) }));
      keep({ scan: { ...scan, apps: named(scan.apps), startup: named(scan.startup) } });
    });
  const loadHealth = () => api.getGamingHealth().then((health) => keep({ health }));
  const loadGames = () => api.getAllGameTips(readGoals()).then((games) => keep({ games }));

  const run = async () => {
    if (busy) return;
    setBusy(true);
    last = null;
    setFound({ scan: null, health: null, games: null });
    await Promise.allSettled([loadApps(), loadHealth(), loadGames()]);
    if (alive.current) setBusy(false);
  };

  useEffect(() => {
    alive.current = true;
    // Back from Windows' settings or a game: those lines may have changed.
    const refresh = () => {
      if (!last) return;
      void loadHealth().catch(() => {});
      void loadGames().catch(() => {});
    };
    window.addEventListener("focus", refresh);
    return () => {
      alive.current = false;
      window.removeEventListener("focus", refresh);
    };
  }, []);

  const { scan, health, games } = found ?? { scan: null, health: null, games: null };
  const closable = scan?.apps.filter((a) => a.advice === "off") ?? [];
  const useless = scan?.startup.filter((s) => s.enabled && s.advice === "off") ?? [];
  const wrong = health?.filter((h) => h.state === "warn") ?? [];
  const gamesToDo = games?.filter((g) => toChange(g) > 0).length ?? 0;
  const total = closable.length + useless.length + wrong.length + gamesToDo;

  const waiting = busy
    ? pick("Analyse en cours…", "Scanning…", "Analizando…", "Wird geprüft…", "Skanowanie…")
    : pick("Pas encore analysé", "Not scanned yet", "Sin analizar", "Noch nicht geprüft", "Jeszcze nie sprawdzono");
  const fine = pick("Rien à changer", "Nothing to change", "Nada que cambiar", "Nichts zu ändern", "Nic do zmiany");

  const section = (id: string, icon: Parameters<typeof Fold>[0]["icon"], title: string, summary: string, ready: boolean, body: ReactNode) => (
    <Fold id={`scan-${id}`} icon={icon} title={title} summary={summary} open={open === id && ready} onToggle={() => (ready ? setOpen(open === id ? null : id) : (setOpen(id), void run()))}>
      {body}
    </Fold>
  );

  return (
    <div className="flex flex-col gap-2">
      <div className="rounded-2xl bg-white/[0.05] p-5 flex flex-wrap items-center justify-between gap-4">
        <div className="min-w-0">
          <div className="text-base font-semibold text-white" role="status">
            {!found
              ? pick("Scan du PC", "PC scan", "Análisis del PC", "PC-Scan", "Skan komputera")
              : busy
                ? waiting
                : total > 0
                  ? pick(`Améliorations possibles : ${total}`, `Possible improvements: ${total}`, `Mejoras posibles: ${total}`, `Mögliche Verbesserungen: ${total}`, `Możliwe ulepszenia: ${total}`)
                  : pick("Votre PC est prêt à jouer", "Your PC is ready to play", "Tu PC está listo para jugar", "Dein PC ist spielbereit", "Komputer gotowy do gry")}
          </div>
          <p className="text-xs text-white/50 mt-1 max-w-xl">
            {pick(
              "Kuro cherche ce qui ralentit vos jeux. Rien n'est fermé ni changé sans votre accord.",
              "Kuro looks for what slows your games down. Nothing is closed or changed without your OK.",
              "Kuro busca lo que ralentiza tus juegos. Nada se cierra ni se cambia sin tu permiso.",
              "Kuro sucht, was deine Spiele bremst. Ohne dein Okay wird nichts geschlossen oder geändert.",
              "Kuro szuka tego, co spowalnia gry. Bez twojej zgody nic nie zostanie zamknięte ani zmienione."
            )}
          </p>
        </div>
        <button type="button" disabled={busy} onClick={() => void run()} className={found ? QUIET : PRIMARY}>
          {busy ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : found ? <RotateCcw className="w-3.5 h-3.5" /> : <Search className="w-3.5 h-3.5" />}
          {found ? pick("Analyser à nouveau", "Scan again", "Analizar de nuevo", "Erneut prüfen", "Skanuj ponownie") : pick("Analyser mon PC", "Scan my PC", "Analizar mi PC", "Meinen PC prüfen", "Skanuj komputer")}
        </button>
      </div>

      {section(
        "apps",
        LayoutGrid,
        pick("Applis ouvertes", "Open apps", "Apps abiertas", "Offene Apps", "Otwarte aplikacje"),
        !scan ? waiting : closable.length === 0 ? fine : `${pick(`${closable.length} à fermer pour jouer`, `${closable.length} to close while playing`, `${closable.length} por cerrar para jugar`, `${closable.length} zum Spielen schließen`, `Zamknij na czas gry: ${closable.length}`)} · ${memory(closable.reduce((sum, a) => sum + a.ram_mb, 0), pick)}`,
        scan !== null,
        scan && <OpenApps scan={scan} rescan={loadApps} />
      )}
      {section(
        "startup",
        Timer,
        pick("Applis au démarrage", "Startup apps", "Apps de inicio", "Autostart-Apps", "Aplikacje startowe"),
        !scan ? waiting : useless.length === 0 ? fine : pick(`${useless.length} inutiles sur ${scan.startup.filter((s) => s.enabled).length} actives`, `${useless.length} useless of ${scan.startup.filter((s) => s.enabled).length} on`, `${useless.length} inútiles de ${scan.startup.filter((s) => s.enabled).length} activas`, `${useless.length} von ${scan.startup.filter((s) => s.enabled).length} aktiven unnötig`, `Zbędne: ${useless.length} z ${scan.startup.filter((s) => s.enabled).length} włączonych`),
        scan !== null,
        scan && <StartupApps scan={scan} onChange={(startup) => keep({ scan: { ...scan, startup } })} />
      )}
      {section(
        "windows",
        SlidersHorizontal,
        pick("Windows et matériel", "Windows and hardware", "Windows y hardware", "Windows und Hardware", "Windows i sprzęt"),
        !health ? waiting : wrong.length === 0 ? fine : pick(`${wrong.length} à corriger`, `${wrong.length} to fix`, `${wrong.length} por corregir`, `${wrong.length} zu beheben`, `Do poprawy: ${wrong.length}`),
        health !== null,
        health && <HealthRows items={health} onFixed={() => void loadHealth()} />
      )}
      {section(
        "games",
        Gamepad2,
        pick("Réglages conseillés par jeu", "Recommended settings per game", "Ajustes recomendados por juego", "Empfohlene Einstellungen pro Spiel", "Zalecane ustawienia dla gry"),
        !games ? waiting : gamesToDo === 0 ? fine : pick(`Jeux à régler : ${gamesToDo}`, `Games to adjust: ${gamesToDo}`, `Juegos por ajustar: ${gamesToDo}`, `Spiele zum Einstellen: ${gamesToDo}`, `Gry do ustawienia: ${gamesToDo}`),
        games !== null,
        games && <Games games={games} onChange={(next) => keep({ games: next })} />
      )}
    </div>
  );
}
