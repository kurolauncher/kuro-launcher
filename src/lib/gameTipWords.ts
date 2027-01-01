/** Words of the advice from game_tips.rs: [fr, en, es, de, pl]. */
type Five = [string, string, string, string, string];
type Pick = (...words: Five) => string;

interface Words {
  label: Five;
  /** Why, when the name alone doesn't say it. */
  why?: Five;
}

const TIPS: Record<string, Words> = {
  frame_limit: {
    label: ["Limite d'images par seconde", "Frame rate limit", "Límite de fotogramas", "Bildraten-Limit", "Limit klatek"],
    why: [
      "Plus basse que votre écran, elle vous prive d'images qu'il sait afficher. Avec G-Sync ou FreeSync, mettez 3 de moins que l'écran.",
      "Set below your screen, it holds back frames the screen could show. With G-Sync or FreeSync, use 3 less than the screen.",
      "Por debajo de tu pantalla, te quita fotogramas que podría mostrar. Con G-Sync o FreeSync, pon 3 menos que la pantalla.",
      "Unter der Bildschirmrate fehlen dir Bilder, die er zeigen könnte. Mit G-Sync oder FreeSync: 3 weniger als der Bildschirm.",
      "Poniżej możliwości ekranu tracisz klatki, które mógłby pokazać. Z G-Sync lub FreeSync ustaw 3 mniej niż ekran.",
    ],
  },
  vsync: {
    label: ["Synchronisation verticale", "V-Sync", "Sincronización vertical", "V-Sync", "Synchronizacja pionowa"],
    why: ["Ajoute du retard entre la souris et l'image.", "Adds delay between your mouse and the picture.", "Añade retraso entre el ratón y la imagen.", "Verzögert das Bild gegenüber der Maus.", "Zwiększa opóźnienie między myszą a obrazem."],
  },
  reflex: {
    label: ["NVIDIA Reflex (faible latence)", "NVIDIA Reflex (low latency)", "NVIDIA Reflex (baja latencia)", "NVIDIA Reflex (geringe Latenz)", "NVIDIA Reflex (małe opóźnienie)"],
    why: ["Réduit le retard quand la carte graphique est à fond.", "Cuts delay when the graphics card is maxed out.", "Reduce el retraso cuando la gráfica va al máximo.", "Senkt die Verzögerung, wenn die Grafikkarte ausgelastet ist.", "Zmniejsza opóźnienie, gdy karta graficzna pracuje na maksa."],
  },
  fullscreen: {
    label: ["Mode d'affichage", "Display mode", "Modo de pantalla", "Anzeigemodus", "Tryb wyświetlania"],
    why: ["Le plein écran donne le moins de retard. Sans bordure convient si vous changez souvent de fenêtre.", "Fullscreen has the least delay. Borderless is fine if you switch windows often.", "La pantalla completa tiene el menor retraso. Sin bordes vale si cambias mucho de ventana.", "Vollbild hat die geringste Verzögerung. Randlos ist okay, wenn du oft Fenster wechselst.", "Pełny ekran ma najmniejsze opóźnienie. Bez ramek jest w porządku, jeśli często zmieniasz okna."],
  },
  shadows: {
    label: ["Ombres", "Shadows", "Sombras", "Schatten", "Cienie"],
    why: ["Parmi les réglages les plus lourds.", "One of the heaviest settings.", "De los ajustes más pesados.", "Eine der teuersten Einstellungen.", "Jedno z najcięższych ustawień."],
  },
  gi: {
    label: ["Éclairage global", "Global illumination", "Iluminación global", "Globale Beleuchtung", "Oświetlenie globalne"],
    why: ["Le réglage le plus lourd des jeux récents.", "The heaviest setting in recent games.", "El ajuste más pesado de los juegos recientes.", "Die teuerste Einstellung in neuen Spielen.", "Najcięższe ustawienie w nowych grach."],
  },
  reflections: {
    label: ["Reflets", "Reflections", "Reflejos", "Spiegelungen", "Odbicia"],
    why: ["Lourds, et presque invisibles en pleine action.", "Heavy, and barely noticeable in action.", "Pesados y casi invisibles en plena acción.", "Teuer und im Gefecht kaum zu sehen.", "Ciężkie i prawie niewidoczne w akcji."],
  },
  ao: {
    label: ["Occlusion ambiante", "Ambient occlusion", "Oclusión ambiental", "Umgebungsverdeckung", "Okluzja otoczenia"],
    why: ["Assombrit les coins : joli, mais coûteux.", "Darkens corners: pretty, but costly.", "Oscurece las esquinas: bonito pero costoso.", "Dunkelt Ecken ab: hübsch, aber teuer.", "Przyciemnia rogi: ładne, ale kosztowne."],
  },
  volumetric: {
    label: ["Brouillard et lumière volumétriques", "Volumetric fog and light", "Niebla y luz volumétricas", "Volumetrischer Nebel und Licht", "Mgła i światło wolumetryczne"],
    why: ["Coûte beaucoup d'images pour peu de différence.", "Costs many frames for little difference.", "Cuesta muchos fotogramas y apenas se nota.", "Kostet viele Bilder bei wenig Unterschied.", "Zabiera dużo klatek, a różnica jest mała."],
  },
  msaa: {
    label: ["Anticrénelage MSAA", "MSAA anti-aliasing", "Antialiasing MSAA", "MSAA-Kantenglättung", "Wygładzanie MSAA"],
    why: ["Très lourd à haute valeur.", "Very heavy at high values.", "Muy pesado en valores altos.", "Bei hohen Werten sehr teuer.", "Bardzo ciężkie przy wysokich wartościach."],
  },
  reflection_msaa: { label: ["MSAA des reflets", "Reflection MSAA", "MSAA de reflejos", "MSAA der Spiegelungen", "MSAA odbić"] },
  textures: {
    label: ["Textures", "Textures", "Texturas", "Texturen", "Tekstury"],
    why: ["Dépend de la mémoire de votre carte graphique, presque pas des images par seconde.", "Depends on your graphics card's memory, hardly on frame rate.", "Depende de la memoria de tu gráfica, casi no de los fotogramas.", "Hängt vom Speicher der Grafikkarte ab, kaum von der Bildrate.", "Zależy od pamięci karty graficznej, prawie nie od liczby klatek."],
  },
  multithread: {
    label: ["Rendu multithread", "Multithreaded rendering", "Renderizado multihilo", "Multithread-Rendering", "Renderowanie wielowątkowe"],
    why: ["Utilise tous les cœurs de votre processeur, qui en a assez.", "Uses all the cores of your processor, which has enough of them.", "Usa todos los núcleos de tu procesador, que tiene suficientes.", "Nutzt alle Kerne deines Prozessors, und davon hast du genug.", "Używa wszystkich rdzeni procesora, a masz ich wystarczająco."],
  },
  render_mode: {
    label: ["Mode de rendu", "Rendering mode", "Modo de renderizado", "Rendering-Modus", "Tryb renderowania"],
    why: ["Le mode Performance allège presque tout. Le jeu doit redémarrer.", "Performance mode lightens almost everything. The game must restart.", "El modo Rendimiento aligera casi todo. Hay que reiniciar el juego.", "Der Leistungsmodus entlastet fast alles. Das Spiel muss neu starten.", "Tryb Wydajność odciąża prawie wszystko. Gra musi się uruchomić ponownie."],
  },
  render_scale: {
    label: ["Échelle de rendu", "Render scale", "Escala de renderizado", "Renderskalierung", "Skala renderowania"],
    why: ["Au-delà de 100 %, le jeu calcule plus d'image que l'écran n'en montre.", "Above 100%, the game draws more than the screen can show.", "Por encima del 100 %, el juego calcula más de lo que muestra la pantalla.", "Über 100 % berechnet das Spiel mehr, als der Bildschirm zeigt.", "Powyżej 100% gra liczy więcej, niż pokaże ekran."],
  },
  dynamic_shadows: {
    label: ["Ombres dynamiques", "Dynamic shadows", "Sombras dinámicas", "Dynamische Schatten", "Cienie dynamiczne"],
    why: ["Montre l'ombre d'un joueur avant qu'il n'apparaisse.", "Shows a player's shadow before they appear.", "Muestra la sombra de un jugador antes de que aparezca.", "Zeigt den Schatten eines Spielers, bevor er auftaucht.", "Pokazuje cień gracza, zanim się pojawi."],
  },
  sodium: {
    label: ["Mod Sodium (gratuit)", "Sodium mod (free)", "Mod Sodium (gratis)", "Sodium-Mod (kostenlos)", "Mod Sodium (darmowy)"],
    why: ["Refait l'affichage du jeu : le plus gros gain possible, sans rien changer à l'image.", "Rewrites how the game draws: the biggest gain there is, with the same picture.", "Rehace el dibujado del juego: la mayor mejora posible, con la misma imagen.", "Erneuert die Darstellung: der größte mögliche Gewinn bei gleichem Bild.", "Przebudowuje rysowanie gry: największy możliwy zysk przy tym samym obrazie."],
  },
  render_distance: {
    label: ["Distance d'affichage", "Render distance", "Distancia de renderizado", "Sichtweite", "Odległość renderowania"],
    why: ["Le réglage qui pèse le plus dans Minecraft.", "The setting that weighs the most in Minecraft.", "El ajuste que más pesa en Minecraft.", "Die teuerste Einstellung in Minecraft.", "Najcięższe ustawienie w Minecrafcie."],
  },
  simulation_distance: {
    label: ["Distance de simulation", "Simulation distance", "Distancia de simulación", "Simulationsweite", "Odległość symulacji"],
    why: ["Pèse sur le processeur.", "Loads the processor.", "Carga el procesador.", "Belastet den Prozessor.", "Obciąża procesor."],
  },
  grass: {
    label: ["Herbe", "Grass", "Hierba", "Gras", "Trawa"],
    why: ["Fait chuter les images dès que vous sortez de la ville.", "Drops frames as soon as you leave the city.", "Baja los fotogramas en cuanto sales de la ciudad.", "Kostet Bilder, sobald du die Stadt verlässt.", "Zabiera klatki, gdy tylko wyjedziesz z miasta."],
  },
  far_detail: {
    label: ["Échelle des distances étendue", "Extended distance scaling", "Escala de distancia extendida", "Erweiterte Distanzskalierung", "Rozszerzona skala odległości"],
    why: ["Coûte beaucoup, pour des détails très lointains.", "Costs a lot, for very distant details.", "Cuesta mucho para detalles muy lejanos.", "Kostet viel für sehr weit entfernte Details.", "Dużo kosztuje, a dotyczy bardzo odległych szczegółów."],
  },
  ray_tracing: {
    label: ["Ray tracing", "Ray tracing", "Ray tracing", "Raytracing", "Ray tracing"],
    why: ["Magnifique, mais divise souvent les images par seconde.", "Beautiful, but often cuts the frame rate heavily.", "Precioso, pero suele hundir los fotogramas.", "Wunderschön, senkt die Bildrate aber oft stark.", "Piękny, ale często mocno obniża liczbę klatek."],
  },
  frame_generation: {
    label: ["Génération d'images", "Frame generation", "Generación de fotogramas", "Frame-Generierung", "Generowanie klatek"],
    why: ["L'image paraît plus fluide, mais réagit plus tard. À éviter en compétition.", "Looks smoother, but reacts later. Avoid it in competition.", "Se ve más fluido, pero responde más tarde. Evítalo al competir.", "Wirkt flüssiger, reagiert aber später. Im Wettkampf meiden.", "Obraz wygląda płynniej, ale reaguje później. Unikaj w rywalizacji."],
  },
  nanite: { label: ["Géométrie Nanite", "Nanite geometry", "Geometría Nanite", "Nanite-Geometrie", "Geometria Nanite"] },
  water: { label: ["Reflets de l'eau", "Water reflections", "Reflejos del agua", "Wasserspiegelungen", "Odbicia w wodzie"] },
  sun_shadows: { label: ["Ombres du soleil", "Sun shadows", "Sombras del sol", "Sonnenschatten", "Cienie słoneczne"] },
  grass_shadows: { label: ["Ombres de l'herbe", "Grass shadows", "Sombras de la hierba", "Grasschatten", "Cienie trawy"] },
  long_shadows: { label: ["Ombres longues", "Long shadows", "Sombras largas", "Lange Schatten", "Długie cienie"] },
  entity_shadows: { label: ["Ombres des créatures", "Entity shadows", "Sombras de entidades", "Objektschatten", "Cienie stworzeń"] },
  tree_tessellation: { label: ["Tessellation des arbres", "Tree tessellation", "Teselado de árboles", "Baum-Tessellation", "Teselacja drzew"] },
  shaders: { label: ["Ombrage (shaders)", "Shader detail", "Sombreadores", "Shader-Details", "Szczegółowość cieniowania"] },
  particles: { label: ["Particules", "Particles", "Partículas", "Partikel", "Cząsteczki"] },
  effects: { label: ["Effets", "Effects", "Efectos", "Effekte", "Efekty"] },
  post: { label: ["Post-traitement", "Post-processing", "Posprocesado", "Nachbearbeitung", "Postprocessing"] },
  foliage: { label: ["Végétation", "Foliage", "Vegetación", "Vegetation", "Roślinność"] },
  view_distance: { label: ["Distance de vue", "View distance", "Distancia de visión", "Sichtweite", "Zasięg widzenia"] },
  fog: { label: ["Brouillard", "Fog detail", "Niebla", "Nebel", "Mgła"] },
  model: { label: ["Détail des modèles", "Model detail", "Detalle de modelos", "Modelldetails", "Szczegółowość modeli"] },
  material: { label: ["Qualité des matériaux", "Material quality", "Calidad de materiales", "Materialqualität", "Jakość materiałów"] },
  detail: { label: ["Qualité des détails", "Detail quality", "Calidad de detalles", "Detailqualität", "Jakość szczegółów"] },
  interface: { label: ["Qualité de l'interface", "UI quality", "Calidad de la interfaz", "UI-Qualität", "Jakość interfejsu"] },
  environment: { label: ["Décors", "Environment quality", "Entorno", "Umgebung", "Otoczenie"] },
  bloom: { label: ["Éblouissement (bloom)", "Bloom", "Resplandor (bloom)", "Bloom", "Poświata (bloom)"] },
  distortion: { label: ["Distorsion", "Distortion", "Distorsión", "Verzerrung", "Zniekształcenia"] },
  motion_blur: { label: ["Flou de mouvement", "Motion blur", "Desenfoque de movimiento", "Bewegungsunschärfe", "Rozmycie ruchu"] },
  decals: { label: ["Impacts de balles", "Impact marks", "Marcas de impacto", "Einschusslöcher", "Ślady trafień"] },
  ragdolls: { label: ["Chutes des corps", "Ragdolls", "Ragdolls", "Ragdolls", "Ragdolle"] },
  clouds: { label: ["Nuages", "Clouds", "Nubes", "Wolken", "Chmury"] },
  antialiasing: { label: ["Anticrénelage", "Anti-aliasing", "Antialiasing", "Kantenglättung", "Wygładzanie krawędzi"] },
};

const VALUES: Record<string, Five> = {
  off: ["Désactivé", "Off", "Desactivado", "Aus", "Wyłączone"],
  on: ["Activé", "On", "Activado", "An", "Włączone"],
  on_boost: ["Activé + Boost", "On + Boost", "Activado + Boost", "An + Boost", "Włączone + Boost"],
  very_low: ["Très bas", "Very low", "Muy bajo", "Sehr niedrig", "Bardzo niskie"],
  low: ["Bas", "Low", "Bajo", "Niedrig", "Niskie"],
  medium: ["Moyen", "Medium", "Medio", "Mittel", "Średnie"],
  high: ["Élevé", "High", "Alto", "Hoch", "Wysokie"],
  very_high: ["Très élevé", "Very high", "Muy alto", "Sehr hoch", "Bardzo wysokie"],
  ultra: ["Ultra", "Ultra", "Ultra", "Ultra", "Ultra"],
  epic: ["Épique", "Epic", "Épico", "Episch", "Epickie"],
  cinematic: ["Cinématique", "Cinematic", "Cinemático", "Filmreif", "Filmowe"],
  normal: ["Normal", "Normal", "Normal", "Normal", "Normalne"],
  static: ["Statique", "Static", "Estática", "Statisch", "Statyczne"],
  ssgi_low: ["SSGI, qualité basse", "SSGI, low quality", "SSGI, calidad baja", "SSGI, niedrige Qualität", "SSGI, niska jakość"],
  unlimited: ["Illimitée", "Unlimited", "Ilimitado", "Unbegrenzt", "Bez limitu"],
  fullscreen: ["Plein écran", "Fullscreen", "Pantalla completa", "Vollbild", "Pełny ekran"],
  borderless: ["Fenêtré sans bordure", "Borderless window", "Ventana sin bordes", "Randloses Fenster", "Okno bez ramek"],
  windowed: ["Fenêtré", "Windowed", "En ventana", "Fenster", "W oknie"],
  performance: ["Performance", "Performance", "Rendimiento", "Leistung", "Wydajność"],
  directx: ["DirectX", "DirectX", "DirectX", "DirectX", "DirectX"],
  all: ["Toutes", "All", "Todas", "Alle", "Wszystkie"],
  try: ["À essayer", "Worth trying", "Pruébalo", "Ausprobieren", "Warto spróbować"],
};

const MENUS: Record<string, Five> = {
  video: ["Dans le jeu : Options, puis Vidéo", "In the game: Options, then Video", "En el juego: Opciones y luego Vídeo", "Im Spiel: Optionen, dann Video", "W grze: Opcje, potem Wideo"],
  graphics: ["Dans le jeu : Options, puis Graphismes", "In the game: Options, then Graphics", "En el juego: Opciones y luego Gráficos", "Im Spiel: Optionen, dann Grafik", "W grze: Opcje, potem Grafika"],
};

export function tipWords(id: string, pick: Pick): { label: string; why: string | null } {
  const words = TIPS[id];
  return { label: words ? pick(...words.label) : id, why: words?.why ? pick(...words.why) : null };
}

/** "fps:180", "chunks:12", "%:100", "x4" or one of the words above. */
export function tipValue(code: string, pick: Pick): string {
  const [unit, amount] = code.split(":");
  if (unit === "fps") return `${amount} FPS`;
  if (unit === "%") return `${amount} %`;
  if (unit === "chunks") return `${amount} chunks`;
  return VALUES[code] ? pick(...VALUES[code]) : code;
}

export const tipMenu = (menu: string, pick: Pick): string => (MENUS[menu] ? pick(...MENUS[menu]) : "");

/** Every code the page can word, for the check against game_tips.rs. */
export const TIP_IDS = Object.keys(TIPS);
export const TIP_VALUES = Object.keys(VALUES);
