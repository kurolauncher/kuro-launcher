import type { PlatformInfo } from "../types";
import type { SettingsTab } from "../components/SettingsView";
import type { PickFn } from "./i18n";

/** A setting the search can find. */
export interface SettingEntry {
  tab: SettingsTab;
  /** Folded part of the tab it is in. */
  fold?: string;
  /** Exactly the texts of the setting's title (fr, en, es, de, pl): the search
   *  scrolls to the title with this text. Without pl, the Polish dictionary has it. */
  label: [fr: string, en: string, es?: string, de?: string, pl?: string];
  /** Other words people look for. */
  words?: string;
  /** Only where the setting exists: an OS or a platform feature. */
  needs?: "windows" | "linux" | keyof PlatformInfo;
  /** Under "Advanced settings" of the Performance tab. */
  advanced?: boolean;
}

const SETTINGS: SettingEntry[] = [
  { tab: "captures", label: ["Clips", "Clipping", "Clips", "Clips"], words: "replay medal record" },
  { tab: "captures", label: ["Enregistrer aussi sans jeu", "Record without a game too", "Grabar también sin juego", "Auch ohne Spiel aufnehmen", "Nagrywaj też bez gry"], words: "replay desktop bureau" },
  { tab: "captures", label: ["Clipper uniquement le jeu", "Clip the game only", "Clipear solo el juego", "Nur das Spiel clippen", "Klipuj tylko grę"], words: "alt-tab", needs: "windows" },
  { tab: "captures", fold: "repair", label: ["Dépendances de capture", "Capture dependencies", "Dependencias de captura", "Aufnahme-Abhängigkeiten", "Zależności nagrywania"], words: "ffmpeg repair" },
  { tab: "captures", label: ["Raccourcis globaux (actifs en jeu)", "Global hotkeys (active in-game)", "Atajos globales (activos en juego)", "Globale Kürzel (im Spiel aktiv)"], words: "keyboard shortcut keys" },
  { tab: "captures", label: ["Sauvegarder le clip Replay", "Save Replay clip", "Guardar clip de repetición", "Replay-Clip speichern"], words: "hotkey shortcut f9" },
  { tab: "captures", label: ["Prendre un screenshot", "Take screenshot", "Tomar captura de pantalla", "Screenshot aufnehmen"], words: "hotkey shortcut f8" },
  { tab: "captures", label: ["Poser un marqueur sur la timeline", "Place timeline bookmark", "Colocar marcador en la línea de tiempo", "Markierung auf Timeline setzen"], words: "hotkey shortcut f10 marker" },
  { tab: "captures", fold: "share", label: ["Liens de partage via Streamable", "Share links via Streamable", "Enlaces vía Streamable", "Freigabelinks über Streamable", "Linki przez Streamable"], words: "account upload" },
  { tab: "captures", fold: "overlay", label: ["Afficher l'overlay lors d'un clip / auto-clip", "Show overlay on clip / auto-clip", "Mostrar overlay en clip / auto-clip", "Overlay bei Clip / Auto-Clip anzeigen"], words: "notification" },
  { tab: "captures", fold: "overlay", label: ["Position de l'overlay", "Overlay position", "Posición del overlay", "Overlay-Position"], words: "corner" },
  { tab: "captures", fold: "quality", label: ["Durée du Replay", "Replay duration", "Duración de repetición", "Replay-Dauer"], words: "buffer seconds length" },
  { tab: "captures", fold: "quality", label: ["Fréquence d'images", "Frame rate", "Tasa de fotogramas", "Bildrate"], words: "fps 30 60 120" },
  { tab: "captures", fold: "quality", label: ["Codec vidéo matériel", "Hardware video codec", "Códec de vídeo por hardware", "Hardware-Videocodec"], words: "h264 hevc av1 nvenc encoder" },
  { tab: "captures", fold: "quality", label: ["Qualité d'encodage", "Encoding quality", "Calidad de codificación", "Codierungsqualität"], words: "bitrate" },
  { tab: "captures", fold: "quality", label: ["Résolution", "Resolution", "Resolución", "Auflösung"], words: "1080p 1440p 4k" },
  { tab: "captures", fold: "files", label: ["Dossier de sauvegarde", "Save folder", "Carpeta de guardado", "Speicherordner"], words: "directory path location" },
  { tab: "captures", fold: "files", label: ["Inclure le curseur", "Include cursor", "Incluir cursor", "Mauszeiger einschließen"], words: "mouse" },
  { tab: "captures", fold: "files", label: ["Source audio des clips", "Clip audio source", "Fuente de audio de clips", "Clip-Audioquelle"], words: "sound device speakers" },
  { tab: "captures", fold: "files", label: ["Microphone (Double piste mixée)", "Microphone (Dual mixed track)", "Micrófono (Doble pista mezclada)", "Mikrofon (Gemischte Doppelspur)"], words: "mic voice" },
  { tab: "captures", fold: "files", label: ["Suppression de bruit du microphone", "Microphone noise suppression", "Supresión de ruido del micrófono", "Mikrofon-Rauschunterdrückung"], words: "mic" },
  { tab: "captures", fold: "files", label: ["Limite de stockage automatique", "Automatic storage limit", "Límite de almacenamiento automático", "Automatisches Speicherlimit"], words: "disk space gb cleanup" },
  { tab: "captures", fold: "files", label: ["Son de confirmation", "Confirmation sound", "Sonido de confirmación", "Bestätigungston"], words: "chime audio" },
  { tab: "captures", fold: "files", label: ["Son du jeu seul", "Game sound only", "Solo el sonido del juego", "Nur Spielton", "Tylko dźwięk gry"], words: "discord music audio clip" },
  { tab: "captures", fold: "files", label: ["Jeu et micro sur des pistes séparées", "Game and mic on separate tracks", "Juego y micro en pistas separadas", "Spiel und Mikro auf eigenen Spuren", "Gra i mikrofon na osobnych ścieżkach"], words: "audio sound track edit montage volume" },
  { tab: "captures", fold: "files", label: ["Commandes vocales", "Voice commands", "Comandos de voz", "Sprachbefehle", "Polecenia głosowe"], words: "kuro clip speech microphone", needs: "windows" },
  { tab: "captures", fold: "autoclip", label: ["Auto-Clip sur succès Steam", "Auto-Clip on Steam achievement", "Auto-Clip al desbloquear logro Steam", "Auto-Clip bei Steam-Erfolg"], words: "autoclip" },
  { tab: "captures", fold: "autoclip", label: ["Auto-Clip CS2 (Multi-kills via GSI)", "CS2 Auto-Clip (Multi-kills via GSI)", "Auto-Clip CS2 (Multi-kills vía GSI)", "CS2 Auto-Clip (Multi-Kills via GSI)"], words: "counter-strike autoclip" },
  { tab: "captures", fold: "autoclip", label: ["Auto-Clip Dota 2 (GSI officiel)", "Dota 2 Auto-Clip (official GSI)", "Auto-Clip Dota 2 (GSI oficial)", "Dota 2 Auto-Clip (offizielle GSI)"], words: "autoclip" },
  { tab: "captures", fold: "autoclip", label: ["Auto-Clip Universel (OCR natif Windows)", "Universal Auto-Clip (Windows native OCR)", "Auto-Clip Universal (OCR nativo de Windows)", "Universelles Auto-Clip (natives Windows-OCR)"], words: "autoclip valorant", needs: "ocr" },
  { tab: "captures", fold: "autoclip", label: ["Auto-Clip League of Legends (Riot Live API)", "League of Legends Auto-Clip (Riot Live API)", "Auto-Clip League of Legends (Riot Live API)", "League of Legends Auto-Clip (Riot Live API)"], words: "lol autoclip" },
  { tab: "captures", fold: "autoclip", label: ["Auto-Clip Fortnite (rediffusions)", "Fortnite Auto-Clip (replays)", "Auto-Clip Fortnite (repeticiones)", "Fortnite Auto-Clip (Wiederholungen)", "Auto-Clip Fortnite (powtórki)"], words: "autoclip" },
  { tab: "captures", fold: "autoclip", label: ["Kills minimum pour un clip (Valorant, CS2)", "Kills needed for a clip (Valorant, CS2)", "Kills mínimos por clip (Valorant, CS2)", "Kills für einen Clip (Valorant, CS2)", "Zabójstwa potrzebne do klipu (Valorant, CS2)"], words: "autoclip" },
  { tab: "captures", fold: "autoclip", label: ["Clipper aussi les kills seuls", "Also clip single kills", "Clipear también kills sueltos", "Auch einzelne Kills clippen", "Klipuj też pojedyncze zabójstwa"], words: "autoclip" },
  { tab: "captures", fold: "autoclip", label: ["Cooldown entre 2 Auto-Clips", "Cooldown between Auto-Clips", "Espera entre 2 Auto-Clips", "Abklingzeit zwischen Auto-Clips"], words: "autoclip delay" },
  { tab: "boost", label: ["Profil", "Profile", "Perfil", "Profil", "Profil"], words: "balanced competitive extreme boost preset" },
  { tab: "boost", label: ["Détecter aussi les jeux lancés hors de Kuro", "Also detect games started outside Kuro", "Detectar también juegos abiertos fuera de Kuro", "Auch außerhalb von Kuro gestartete Spiele erkennen", "Wykrywaj też gry uruchomione poza Kuro"], words: "boost automatic" },
  { tab: "boost", label: ["Arrière-plan sur les E-cores", "Background on E-cores", "Segundo plano en los E-cores", "Hintergrund auf E-Kerne", "Tło na rdzeniach E"], words: "boost cpu p-cores", advanced: true },
  { tab: "boost", label: ["Mode efficacité pour l'arrière-plan", "Efficiency mode for background apps", "Modo eficiencia en segundo plano", "Effizienzmodus für Hintergrund-Apps", "Tryb wydajności dla aplikacji w tle"], words: "ecoqos", needs: "eco_qos", advanced: true },
  { tab: "boost", label: ["Calmer les pics CPU", "Tame CPU spikes", "Calmar picos de CPU", "CPU-Spitzen dämpfen", "Uspokajanie skoków CPU"], words: "boost", advanced: true },
  { tab: "boost", label: ["Scan du PC", "PC scan", "Análisis del PC", "PC-Scan", "Skan komputera"], words: "hz screen ram disk vbs hvci check diagnostic driver pilote close fermer applis background" },
  { tab: "boost", label: ["Applis au démarrage", "Startup apps", "Apps de inicio", "Autostart-Apps", "Aplikacje startowe"], words: "scan startup autostart boot run démarrer" },
  { tab: "boost", label: ["Réglages conseillés par jeu", "Recommended settings per game", "Ajustes recomendados por juego", "Empfohlene Einstellungen pro Spiel", "Zalecane ustawienia dla gry"], words: "scan graphics vsync reflex shadows fps profile profil config" },
  { tab: "boost", label: ["Navigateurs et launchers en retrait", "Hold back browsers & launchers", "Navegadores y launchers en segundo plano", "Browser & Launcher bremsen", "Ogranicz przeglądarki i launchery"], words: "boost chrome background", advanced: true },
  { tab: "boost", label: ["Mode « Meilleures performances »", "\"Best performance\" power mode", "Modo «Mejor rendimiento»", "Energiemodus „Beste Leistung“", "Tryb „Najlepsza wydajność”"], words: "boost energy battery", needs: "power_profile", advanced: true },
  { tab: "boost", label: ["Libérer la RAM", "Free up RAM", "Liberar RAM", "RAM freigeben", "Zwalnianie RAM"], words: "boost memory", needs: "ram_trim", advanced: true },
  { tab: "boost", label: ["Mode Jeu Windows", "Windows Game Mode", "Modo Juego de Windows", "Windows-Spielmodus", "Tryb gry Windows"], words: "boost", needs: "windows_game_mode", advanced: true },
  { tab: "boost", label: ["Couper l'enregistrement Xbox Game Bar", "Turn off Xbox Game Bar recording", "Desactivar la grabación de Xbox Game Bar", "Xbox-Game-Bar-Aufnahme aus", "Wyłącz nagrywanie Xbox Game Bar"], words: "dvr", needs: "game_dvr", advanced: true },
  { tab: "boost", label: ["GPU dédié + DirectFlip", "Dedicated GPU + DirectFlip", "GPU dedicada + DirectFlip", "Dedizierte GPU + DirectFlip", "Dedykowane GPU + DirectFlip"], words: "directx graphics latency", needs: "directx", advanced: true },
  { tab: "boost", label: ["Souris 1:1 (sans accélération)", "1:1 mouse (no acceleration)", "Ratón 1:1 (sin aceleración)", "1:1-Maus (ohne Beschleunigung)", "Mysz 1:1 (bez akceleracji)"], words: "aim", needs: "mouse_accel", advanced: true },
  { tab: "boost", label: ["Tester mes FPS", "Test my FPS", "Probar mis FPS", "Meine FPS testen", "Testuj moje FPS"], words: "benchmark presentmon" },
  { tab: "general", fold: "games", label: ["Trouvés sur ce PC", "Found on this PC", "Encontrados en este PC", "Auf diesem PC gefunden", "Znalezione na tym PC"], words: "scan games itch gog" },
  { tab: "general", fold: "games", label: ["Jeux Roblox", "Roblox games", "Juegos de Roblox", "Roblox-Spiele", "Gry Roblox"] },
  { tab: "general", fold: "games", label: ["Ajouter un exécutable (.exe)", "Add an executable (.exe)", "Añadir un ejecutable (.exe)", "Ausführbare Datei (.exe) hinzufügen"], words: "custom game manual" },
  { tab: "general", fold: "games", label: ["Jeux ajoutés", "Added games", "Juegos añadidos", "Hinzugefügte Spiele", "Dodane gry"], words: "custom remove" },
  { tab: "general", fold: "games", label: ["Lanceur Windows par défaut", "Default Windows runner", "Ejecutor de Windows por defecto", "Standard-Windows-Runner", "Domyślny runner dla .exe"], words: "wine proton umu", needs: "linux" },
  { tab: "advanced", fold: "plugins", label: ["Plugins optionnels", "Optional plugins", "Plugins opcionales", "Optionale Plugins", "Opcjonalne pluginy"], words: "minecraft modrinth prism curseforge lunar horizon" },
  { tab: "advanced", fold: "plugins", label: ["Plugins communautaires", "Community plugins", "Plugins de la comunidad", "Community-Plugins", "Pluginy społeczności"], words: "extension" },
  { tab: "appearance", label: ["Design de l'interface", "Interface design", "Diseño de la interfaz", "Oberflächendesign", "Wygląd interfejsu"], words: "classic layout look theme" },
  { tab: "appearance", label: ["Palette des graphiques d'activité", "Activity charts palette", "Paleta de gráficos de actividad", "Farbpalette für Aktivitätsdiagramme"], words: "color colour accent theme" },
  { tab: "appearance", label: ["Vignette d'arrière-plan (Hero)", "Background vignette (Hero)", "Viñeta de fondo (Hero)", "Hintergrund-Vignette (Hero)"], words: "wallpaper dark" },
  { tab: "appearance", label: ["Rangée « Joués récemment » (accueil)", "\"Recently played\" row (home)", "Fila «Jugados recientemente» (inicio)", "Reihe „Zuletzt gespielt“ (Start)"], words: "favorites home" },
  { tab: "appearance", label: ["Pilule profil Steam (en haut)", "Steam profile pill (top)", "Píldora de perfil Steam (arriba)", "Steam-Profil-Pille (oben)"], words: "avatar" },
  { tab: "appearance", label: ["Dock amis Steam (à droite)", "Steam friends dock (right)", "Dock de amigos Steam (derecha)", "Steam-Freunde-Dock (rechts)"] },
  { tab: "appearance", label: ["Mode Low-End / Performance (sans animations)", "Low-End / Performance Mode (no animations)", "Modo Bajo Consumo / Rendimiento (sin animaciones)", "Low-End / Performance-Modus (ohne Animationen)"], words: "reduced motion slow pc" },
  { tab: "general", label: ["Langue", "Language", "Idioma", "Sprache"], words: "langue idioma sprache język english français español deutsch polski" },
  { tab: "general", label: ["Tri par défaut des jeux", "Default game sorting", "Orden predeterminado de juegos", "Standardsortierung der Spiele"], words: "order sort library" },
  { tab: "advanced", label: ["Sauvegarde des réglages", "Settings backup", "Copia de los ajustes", "Einstellungen sichern", "Kopia ustawień"], words: "export import restore transfer pc" },
  { tab: "advanced", label: ["Sélectionner au survol", "Select on hover", "Seleccionar al pasar el ratón", "Beim Überfahren auswählen", "Zaznaczaj po najechaniu"], words: "mouse" },
  { tab: "advanced", label: ["Masquer les jeux jamais lancés (liste rapide)", "Hide unplayed games (quick list)", "Ocultar juegos nunca jugados (lista rápida)", "Ungespielte Spiele ausblenden (Schnellliste)"] },
  { tab: "general", label: ["Réduire le launcher au lancement d'un jeu", "Minimize launcher on game launch", "Minimizar el launcher al iniciar un juego", "Launcher beim Spielstart minimieren"], words: "window" },
  { tab: "general", label: ["Fermer les launchers ouverts par Kuro", "Close launchers opened by Kuro", "Cerrar los launchers abiertos por Kuro", "Von Kuro geöffnete Launcher schließen", "Zamykaj launchery otwarte przez Kuro"], words: "steam epic exit" },
  { tab: "advanced", label: ["Partager des statistiques d'utilisation", "Share usage stats", "Compartir estadísticas de uso", "Nutzungsstatistiken teilen", "Udostępniaj statystyki użycia"], words: "telemetry privacy analytics" },
  { tab: "general", label: ["Continuer en arrière-plan à la fermeture", "Keep running in the background when closed", "Seguir en segundo plano al cerrar", "Beim Schließen im Hintergrund weiterlaufen", "Działaj w tle po zamknięciu"], words: "tray exit quit close" },
  { tab: "advanced", label: ["Fréquence de détection des jeux actifs", "Active game detection frequency", "Frecuencia de detección de juegos activos", "Erkennungsfrequenz aktiver Spiele"], words: "polling seconds process" },
  { tab: "general", fold: "pad", label: ["Navigation à la manette", "Controller navigation", "Navegación con mando", "Controller-Navigation", "Nawigacja kontrolerem"], words: "gamepad pad xbox playstation dualsense" },
  { tab: "general", fold: "pad", label: ["Ramener Kuro au premier plan", "Bring Kuro to the front", "Traer Kuro al frente", "Kuro in den Vordergrund holen", "Przywołaj Kuro na pierwszy plan"], words: "controller gamepad guide button" },
  { tab: "general", label: ["Mise à jour automatique", "Automatic updates", "Actualizaciones automáticas", "Automatische Updates", "Automatyczne aktualizacje"], words: "version upgrade" },
  { tab: "general", label: ["Canal de mise à jour", "Update channel", "Canal de actualización", "Update-Kanal", "Kanał aktualizacji"], words: "dev beta stable version" },
  { tab: "general", label: ["Discord Rich Presence intégré", "Built-in Discord Rich Presence", "Discord Rich Presence integrado", "Integrierte Discord Rich Presence"], words: "rpc status activity" },
  { tab: "general", label: ["Jeux masqués du statut", "Games hidden from the status", "Juegos ocultos del estado", "Im Status ausgeblendete Spiele", "Gry ukryte w statusie"], words: "discord rich presence hide" },
  { tab: "captures", fold: "share", label: ["URL Webhook Discord (envoi clips 1 clic)", "Discord Webhook URL (1-click clip sharing)", "URL Webhook de Discord (envío de clips en 1 clic)", "Discord-Webhook-URL (1-Klick-Clip-Versand)"], words: "share send" },
  { tab: "advanced", fold: "stores", label: ["Installation Steam détectée", "Detected Steam installation", "Instalación de Steam detectada", "Erkannte Steam-Installation"], words: "rescan path folder" },
  { tab: "advanced", fold: "stores", label: ["Installation Epic Games détectée", "Detected Epic Games installation", "Instalación de Epic Games detectada", "Erkannte Epic Games-Installation"], words: "path folder" },
  { tab: "advanced", fold: "stores", label: ["Autres launchers PC (Riot, Battle.net, Ubisoft, EA, GOG, Xbox)", "Other PC launchers (Riot, Battle.net, Ubisoft, EA, GOG, Xbox)", "Otros launchers de PC (Riot, Battle.net, Ubisoft, EA, GOG, Xbox)", "Andere PC-Launcher (Riot, Battle.net, Ubisoft, EA, GOG, Xbox)"] },
  { tab: "advanced", fold: "stores", label: ["Diagnostic des launchers", "Launcher diagnostics", "Diagnóstico de launchers", "Launcher-Diagnose", "Diagnostyka launcherów"], words: "problem log report" },
  { tab: "advanced", label: ["Fonds d'écran personnalisés", "Custom wallpapers", "Fondos de pantalla personalizados", "Benutzerdefinierte Hintergründe"], words: "reset background hero" },
  { tab: "advanced", label: ["Données & configuration locale", "Local data & configuration", "Datos y configuración local", "Lokale Daten & Konfiguration"], words: "settings.json folder logs" },
  { tab: "advanced", label: ["Désinstaller Kuro", "Uninstall Kuro", "Desinstalar Kuro", "Kuro deinstallieren"], words: "remove delete" },
];

/** Lowercase, without accents: "Déposer" is found by "deposer". */
const fold = (s: string) =>
  s
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/ł/g, "l")
    .replace(/ß/g, "ss");

function available(entry: SettingEntry, platform: PlatformInfo | null): boolean {
  if (!entry.needs) return true;
  if (!platform) return false;
  if (entry.needs === "windows" || entry.needs === "linux") return platform.os === entry.needs;
  return Boolean(platform[entry.needs]);
}

/**
 * Settings whose title (in the UI language or English), tab or keywords have
 * every typed word. Titles that match come first.
 */
export function searchSettings(
  query: string,
  pick: PickFn,
  platform: PlatformInfo | null,
  tabLabel: (tab: SettingsTab) => string
): { entry: SettingEntry; title: string }[] {
  const needle = fold(query.trim());
  if (!needle) return [];
  const words = needle.split(/\s+/);
  return SETTINGS.filter((e) => available(e, platform))
    .map((entry) => {
      const title = pick(...entry.label);
      const name = fold(title);
      const all = `${name} ${fold(entry.label[1])} ${fold(tabLabel(entry.tab))} ${fold(entry.words ?? "")}`;
      if (!words.every((w) => all.includes(w))) return null;
      const rank = name.startsWith(needle) ? 0 : words.every((w) => name.includes(w)) ? 1 : 2;
      return { entry, title, rank };
    })
    .filter((r) => r !== null)
    .sort((a, b) => a.rank - b.rank)
    .map(({ entry, title }) => ({ entry, title }));
}
