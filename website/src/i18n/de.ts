import type { Messages } from "./en";

export const de: Messages = {
  seo: {
    title: "Kuro Launcher: alle PC-Spiele in einem kostenlosen Launcher",
    description:
      "Alle Spiele von Steam, Epic, Riot, Battle.net, Xbox, GOG, EA und Ubisoft in einem kostenlosen Launcher für Windows, macOS und Linux, mit automatischen Clips.",
    softwareDescription:
      "Kostenloser, schlanker Launcher für PC-Spiele, entwickelt mit Tauri v2 (Rust) für Windows, macOS und Linux: alle Stores in einer Bibliothek, automatische Clips, GPU-Sofortwiederholung, Kuro Boost, Spielzeitstatistiken und Discord-Status.",
  },
  nav: {
    label: "Hauptnavigation",
    library: "Bibliothek",
    replay: "Sofortwiederholung",
    download: "Download",
    openMenu: "Menü öffnen",
    closeMenu: "Menü schließen",
    language: "Sprache",
    discord: "Kuro auf Discord beitreten",
    kofi: "Kuro auf Ko-fi unterstützen",
    github: "Kuro auf GitHub",
  },
  hero: {
    badge: "Neu",
    announcement: "Kuro 2.1: deine besten Clips als Hochkant-Video",
    title: "Das ist Kuro Launcher",
    subtitle: "Der kostenlose All-in-one-Launcher für PC-Spiele, mit automatischen Clips.",
    native: "Nativ in Rust.",
    light: "Ultraleicht. Ohne Konto.",
    download: "Kuro herunterladen",
    downloadMac: "Für macOS herunterladen",
    downloadLinux: "Für Linux herunterladen",
    chooseFormat: "Download-Format wählen",
    platforms: "Windows, macOS und Linux",
    linuxNote: "x86_64 · auch als .deb und .rpm",
    ram: "RAM-Vergleich und Details",
    ramNote: "44,8 MB statt 480 MB mit Electron",
    explore: "Funktionen ansehen",
    imageAlt: "Startseite des Kuro Launchers mit ELDEN-RING-Artwork, Spielen-Button und zuletzt gespielten Spielen",
    imageCaption: "Kuro Desktop — Startseite mit HD-Artworks, Start per Klick und zuletzt gespielten Spielen",
    expand: "Vergrößern",
  },
  stats: {
    label: "Kuro in Zahlen",
    playingNow: "spielen gerade",
    activeToday: "heute aktive Spieler",
    activeWeek: "aktive Spieler diese Woche",
    launched: "Spielstarts",
    hours: "gespielte Stunden",
    downloads: "Downloads",
  },
  sendToPc: { send: "Kuro an meinen PC senden", copied: "Link kopiert" },
  features: {
    library: {
      title: "Eine Bibliothek für alle PC-Spiele",
      paragraphs: [
        "Kuro erkennt automatisch installierte Spiele von Steam, Epic Games, Riot Games (VALORANT, League of Legends, TFT, LoR, 2XKO), Battle.net (Overwatch 2, Call of Duty, Diablo IV, WoW, Hearthstone), Ubisoft Connect, EA App, GOG Galaxy und Xbox / Microsoft Store. Lokale .exe-Spiele fügst du von Hand hinzu.",
        "Start mit 1 Klick, Erkennung laufender Spiele in Echtzeit, sauberes Beenden von Prozessen, bis zu 16 Favoriten in der oberen Leiste, HD-Hintergründe als Diashow und ausführliche Spielseiten mit Metacritic-Wertung und weltweiter Seltenheit der Steam-Errungenschaften.",
      ],
      cta: "Zum Bibliotheks-Guide",
      alt: "Kuro-Bibliothek: Cover-Raster mit Filtern für jeden Store und Sammlungen",
      caption: "Gemeinsame PC-Bibliothek — Store-Filter, sofortiges Sortieren und Favoriten",
    },
    boost: {
      title: "Automatischer Kuro Boost",
      paragraphs: [
        "Bevor ein Spiel startet, weist Kuro ihm die dedizierte Grafikkarte zu und stellt Windows im Netzbetrieb auf den Modus Beste Leistung. Beim Beenden wird alles zurückgesetzt, oder beim nächsten Start, falls Kuro unterbrochen wurde.",
        "Während du spielst, laufen Hintergrund-Apps (Browser, inaktive Launcher, Spotify, OneDrive, RGB-Tools) mit niedrigerer Priorität und im Effizienzmodus von Windows. Spiel, Audio, Anti-Cheat und Voice-Chat bleiben unberührt. Gaming-Zustand zeigt, was deine Spiele in Windows ausbremst, und auf NVIDIA-Karten bekommt jedes Spiel auf Wunsch sein eigenes FPS-Limit.",
      ],
      cta: "Zum Kuro-Boost-Guide",
      alt: "Kuro-Boost-Ansicht mit Live-Status von CPU, Speicher, Energie und Hintergrund-Apps",
      caption: "Kuro Boost — dedizierte Grafikkarte, Energiemodus und gebremste Hintergrund-Apps",
    },
    replay: {
      title: "GPU-Sofortwiederholung und Auto-Clips",
      paragraphs: [
        "Die letzten Sekunden deines Spiels bleiben im Puffer, direkt auf der Grafikkarte kodiert (NVENC / AMF / QuickSync) in H.264, HEVC oder AV1 mit bis zu 60 FPS. Dazu globale Tastenkürzel (F9 Clip, F8 Screenshot, F10 Lesezeichen) und Mikrofonaufnahme mit Rauschunterdrückung.",
        "Auto-Clips starten bei Highlights von selbst: freigeschaltete Steam-Errungenschaften, Game State Integration von CS2 und Dota 2, Live Client API von League of Legends und Texterkennung von Windows in weiteren Spielen (Kills, Aces, Siege). Wenn du das Spiel schließt, schneidet Kuro Reel die besten zu einem Hochkant-Video, im Takt deiner Musik, wenn du einen Titel auswählst. Clips funktionieren unter Windows und unter Linux mit X11.",
      ],
      cta: "Zum Guide für die Sofortwiederholung",
      alt: "Kuro-Clip-Galerie mit Auto-Clips, Screenshots und Filtern nach Spiel",
      caption: "GPU-Sofortwiederholung — AV1-Puffer mit 60 FPS und Auto-Clips",
    },
    stats: {
      title: "Statistiken und monatliches Wrapped",
      paragraphs: [
        "Genaue Spielzeit: Kuro kombiniert Steam-Daten mit live erfassten Sitzungen bei Epic Games, Riot Games, Battle.net und lokalen .exe-Spielen.",
        "Interaktive Diagramme: Aktivitäts-Heatmap, Verteilung nach Spiel und Plattform, Rekordsitzungen, Serien und ein Monatsrückblick („Wrapped“) mit deinem Spiel Nr. 1, dem Vergleich zum Vormonat, animiertem Top-3-Podium, liebster Spielzeit und längster Sitzung. Auch ein Bild mit deinem Wochenrückblick kannst du direkt teilen.",
      ],
      cta: "Zum Statistik-Guide",
      alt: "Monatlicher Wrapped-Rückblick von Kuro mit Aktivitäts-Heatmap",
      caption: "Statistiken — monatlicher Wrapped-Rückblick und Heatmap des Jahres",
    },
    social: {
      title: "Discord-Status und Freunde",
      paragraphs: [
        "Nativer Discord-Status ohne externe Abhängigkeiten: Im Launcher steht dort „Spielt Kuro“, und sobald ein Spiel läuft, „Spielt <Spielname>“ mit laufender Sitzungszeit.",
        "Behalte deine Steam-Freunde live im Blick und passe dein Profil an: Anzeigename, Avatar, Banner, Farbe des Rings und eigener Status.",
      ],
      cta: "Zum Guide für den Discord-Status",
      alt: "Freundesliste in Kuro mit dem Spiel, das jeder Steam-Freund gerade spielt",
      caption: "Nativer Discord-Status — Profil anpassen und Steam-Freunde live sehen",
    },
  },
  ecosystem: {
    heading: "Unterstützte PC-Launcher und Architektur",
    cards: {
      steam: { category: "Guide · Steam", title: "VDF-Erkennung, Errungenschaften und Freunde live" },
      riot: { category: "Guide · Riot Games", title: "VALORANT, LoL, TFT, LoR und 2XKO" },
      "battlenet-epic": { category: "Guide · Battle.net und Epic", title: "Overwatch 2, CoD, Diablo IV und Epic" },
      "multi-store": { category: "Guide · Weitere Launcher", title: "Ubisoft, EA, GOG, Xbox und lokale .exe" },
      "tauri-rust": { category: "Architektur · Rust", title: "Tauri v2 + Rust · Nativ und ultraleicht" },
    },
    viewAll: "Alle Artikel (auf Englisch)",
  },
  faq: {
    heading: "Fragen zu Kuro",
    intro: "Was die meisten wissen wollen, bevor sie zu einem All-in-one-Launcher wechseln.",
    items: [
      {
        question: "Ist Kuro kostenlos?",
        answer:
          "Ja. Du kannst Kuro kostenlos herunterladen und nutzen. Es läuft lokal auf deinem PC, wird über GitHub-Releases verteilt und aktualisiert sich still im Hintergrund.",
      },
      {
        question: "Ist Kuro Launcher sicher? Warum zeigt Windows eine Warnung?",
        answer:
          "Der gesamte Quellcode von Kuro ist öffentlich auf GitHub, und jedes Installationsprogramm wird daraus von GitHub Actions erstellt. Das Windows-Installationsprogramm hat noch keine Codesignatur, und Windows SmartScreen zeigt bei jeder neuen unsignierten App „Der Computer wurde durch Windows geschützt“. Klicke auf Weitere Informationen und dann auf Trotzdem ausführen. Die Signatur von Updates wird vor der Installation geprüft.",
      },
      {
        question: "Sammelt Kuro Daten?",
        answer:
          "Kuro braucht kein Konto, und deine Bibliothek, Clips und Einstellungen bleiben auf deinem PC. Kuro sendet Nutzungsstatistiken nur, wenn du auf Nachfrage zustimmst: eine zufällige Installations-ID, Version, System, Update-Kanal, gestartete Spiele, Spielzeit und Anzahl der Clips. Der Server ergänzt dein Land und speichert nie deine IP-Adresse. Ändern kannst du das unter Einstellungen → Erweitert. Die Live-Zahlen auf dieser Seite stammen aus diesen Statistiken.",
      },
      {
        question: "Welche Launcher und Stores unterstützt Kuro?",
        answer:
          "Steam, Epic Games, Riot Games (VALORANT, League of Legends, TFT), Battle.net, Ubisoft Connect, EA App, GOG, Xbox / Microsoft Store, Rockstar Games Launcher, Roblox (auch Bloxstrap und Fishstrap), RecompLauncher und Prism Launcher. Außerdem kannst du jedes lokale .exe-Spiel von Hand hinzufügen.",
      },
      {
        question: "Läuft Kuro unter Linux und macOS?",
        answer:
          "Ja. Kuro läuft unter Windows 10/11, macOS und Linux (AppImage, .deb und .rpm). Unter Linux findet es Steam-Spiele (auch mit Proton) und Spiele, die mit Heroic oder Legendary installiert wurden; unter macOS unterstützt es Steam, Epic Games, RecompLauncher und Prism Launcher. Clips und Sofortwiederholung funktionieren unter Windows und unter Linux mit X11 (nicht Wayland); unter macOS macht Kuro nur Screenshots.",
      },
      {
        question: "Wie funktionieren die automatischen Clips von Kuro?",
        answer:
          "Kuro hält die letzten Sekunden deines Spiels in einem Puffer auf der Grafikkarte. Nach einem Kill wartet es ein paar Sekunden auf den nächsten und speichert dann einen einzigen Clip, benannt nach dem besten Moment: Double, Triple, Quadra Kill oder ACE. Dafür liest es den Killfeed von VALORANT, die Game State Integration von CS2 und Dota 2 und die Live Client API von League of Legends sowie nach dem Match die Wiederholungsdateien von Fortnite.",
      },
      {
        question: "Kann Kuro ein eigenes Clip- oder Aufnahmeprogramm ersetzen?",
        answer:
          "Für die meisten Spieler ja. Kuro bietet Auto-Clips im Stil von Medal und eine hardwarekodierte Sofortwiederholung (NVENC, AMF oder Quick Sync), bei der die Bilder auf der Grafikkarte bleiben. Die Aufnahme kostet dadurch kaum CPU-Leistung.",
      },
      {
        question: "Bringt Kuro Boost wirklich mehr FPS?",
        answer:
          "Kuro Boost beseitigt, was ein Spiel ausbremst: Es weist vor dem Start die dedizierte Grafikkarte zu, stellt Windows im Netzbetrieb auf Beste Leistung und senkt die Priorität von Hintergrund-Apps. Beim Beenden wird alles zurückgesetzt, oder beim nächsten Start, falls Kuro unterbrochen wurde. Anti-Cheat, Audio und Voice-Chat bleiben immer unberührt.",
      },
      {
        question: "Wie viel RAM braucht Kuro?",
        answer:
          "Etwa 45 MB im Leerlauf. Kuro ist mit Tauri v2 und Rust entwickelt und nutzt die WebView des Systems, statt wie Electron-Launcher einen kompletten Chromium-Browser mitzubringen.",
      },
      {
        question: "Ist Kuro eine Alternative zu Playnite oder GOG Galaxy?",
        answer:
          "Kuro erfüllt denselben Zweck und bringt alle Stores in eine Bibliothek. Dazu kommen Auto-Clips, GPU-Sofortwiederholung, Kuro Boost, Spielzeitstatistiken mit monatlichem Wrapped und Discord-Status.",
      },
      {
        question: "Stammt Kuro Launcher von Kuro Games?",
        answer:
          "Nein. Kuro Launcher ist ein unabhängiger Launcher für PC-Spiele mit öffentlichem Quellcode und steht in keiner Verbindung zu Kuro Games, dem Studio hinter Wuthering Waves und Punishing: Gray Raven. Für deren Spiele nutzt du den offiziellen Launcher von Kuro Games oder Steam; über Steam installierte Spiele erscheinen in Kuro Launcher zusammen mit dem Rest deiner Bibliothek.",
      },
    ],
  },
  pillars: {
    heading: "Deine komplette Gaming-Zentrale, lokal.",
    text: "Nativ entwickelt für Windows, macOS und Linux mit Tauri v2 (Rust), React und Framer Motion: rahmenloses Fenster, animierter Ladebildschirm, sanftes Scrollen und 4 dunkle Farbpaletten mit HD-Artwork hinter Milchglas.",
    items: [
      "Alle PC-Launcher in Sekunden an einem Ort.",
      "Mehr FPS und Highlights als Clip, ganz automatisch.",
      "Deine Statistiken, dein monatliches Wrapped und deine Freunde live.",
    ],
  },
  cta: { badge: "100 % lokal · Windows, macOS und Linux", heading: "Bereit für Kuro?" },
  footer: {
    palette: "Akzentfarbe von Kuro",
    product: "Produkt",
    productLinks: "Produkt-Links",
    library: "Gemeinsame Bibliothek",
    allArticles: "Alle Artikel",
    blogLinks: "Blog-Links",
    replay: "GPU-Sofortwiederholung",
    wrapped: "Monatliches Wrapped",
    allGames: "Alle Spiele in einem Launcher",
    guides: "Anleitungen",
    community: "Community",
    communityLinks: "Community-Links",
    joinDiscord: "Discord beitreten",
    kofi: "Kuro auf Ko-fi unterstützen",
    github: "GitHub-Repository",
    release: "Neueste Version",
    languages: "Sprachen",
    privacy: "Datenschutz",
  },
  modal: {
    title: "Kuro herunterladen",
    subtitle: "Windows, macOS und Linux · Tauri v2 (Rust)",
    close: "Download-Fenster schließen",
    phoneBefore: "Kuro ist eine Desktop-App für Windows, macOS und Linux. Öffne",
    phoneAfter: "auf deinem Computer, um sie zu installieren.",
    installer: ".EXE-Installer",
    windows: "Kuro für Windows (.exe)",
    mac: "Kuro für macOS (.dmg)",
    linux: "Kuro für Linux",
    ramTitle: "Speicherbedarf im Leerlauf",
    ramNote: "~10-mal leichter als Electron",
    ramOthers: "Typische Electron-Launcher",
    footer: "100 % lokal · Quellcode auf GitHub",
  },
  help: {
    close: "Schließen",
    windows: {
      title: "Dein Download für Windows läuft",
      steps: [
        "Öffne Kuro-Windows-Setup.exe in deinen Downloads.",
        "Wenn Windows „Der Computer wurde durch Windows geschützt“ anzeigt, klicke auf Weitere Informationen und dann auf Trotzdem ausführen. Der Quellcode von Kuro ist öffentlich auf GitHub, das Installationsprogramm ist aber noch nicht signiert.",
        "Kuro findet deine Spiele von Steam, Epic, Xbox, Battle.net und Riot von selbst.",
      ],
    },
    macos: {
      title: "Dein Download für macOS läuft",
      steps: [
        "Öffne Kuro-macOS.dmg und ziehe Kuro in den Ordner Programme.",
        "Wenn macOS Kuro nicht öffnen will, gehe zu Systemeinstellungen → Datenschutz & Sicherheit und klicke auf Dennoch öffnen.",
        "Starte Kuro: Es findet deine Spiele von Steam, Epic und Prism Launcher.",
      ],
    },
    linux: {
      title: "Dein Download für Linux läuft",
      steps: [
        "Mach das AppImage ausführbar: chmod +x Kuro-Linux.AppImage",
        "Starte es. Danach aktualisiert es sich still von selbst.",
        "Lieber ein Paket? .deb und .rpm findest du auf der Release-Seite bei GitHub.",
      ],
    },
  },
  consent: {
    title: "Hilfst du uns, die Website zu verbessern?",
    text: "Wenn du zustimmst, zeichnet Microsoft Clarity deinen Besuch auf (Seiten, Klicks, Scrollen) und setzt Cookies. Die Website funktioniert genauso, wenn du ablehnst.",
    refuse: "Ablehnen",
    accept: "Akzeptieren",
    change: "Besuchsaufzeichnung",
  },
  lightboxClose: "Vorschau schließen",
};
