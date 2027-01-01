import type { Messages } from "./en";

export const es: Messages = {
  seo: {
    title: "Kuro Launcher: todos tus juegos de PC en un launcher gratis",
    description:
      "Todos tus juegos de Steam, Epic, Riot, Battle.net, Xbox, GOG, EA y Ubisoft en un solo launcher gratis para Windows, macOS y Linux, con clips automáticos.",
    softwareDescription:
      "Launcher de juegos de PC gratis y ligero, creado con Tauri v2 (Rust) para Windows, macOS y Linux: todas las tiendas en una biblioteca, clips automáticos, repetición instantánea por GPU, Kuro Boost, estadísticas de juego y estado de Discord.",
  },
  nav: {
    label: "Navegación principal",
    library: "Biblioteca",
    replay: "Repetición instantánea",
    download: "Descargar",
    openMenu: "Abrir el menú",
    closeMenu: "Cerrar el menú",
    language: "Idioma",
    discord: "Únete a Kuro en Discord",
    kofi: "Apoya a Kuro en Ko-fi",
    github: "Kuro en GitHub",
  },
  hero: {
    badge: "Nuevo",
    announcement: "Kuro 2.1: tus mejores clips en un vídeo vertical",
    title: "Descubre Kuro Launcher",
    subtitle: "El launcher de juegos de PC gratis y todo en uno, con clips automáticos.",
    native: "Nativo en Rust.",
    light: "Ultraligero. Sin cuenta.",
    download: "Descargar Kuro",
    downloadMac: "Descargar para macOS",
    downloadLinux: "Descargar para Linux",
    chooseFormat: "Elegir el formato de descarga",
    platforms: "Windows, macOS y Linux",
    linuxNote: "x86_64 · también en .deb y .rpm",
    ram: "Comparativa de RAM y detalles",
    ramNote: "44,8 MB frente a 480 MB con Electron",
    explore: "Ver las funciones",
    imageAlt: "Pantalla de inicio de Kuro con el arte de ELDEN RING, el botón Jugar y los juegos recientes",
    imageCaption: "Kuro Desktop — Inicio con arte HD, inicio en un clic y juegos recientes",
    expand: "Ampliar",
  },
  stats: {
    label: "Kuro en cifras",
    playingNow: "jugando ahora mismo",
    activeToday: "jugadores activos hoy",
    activeWeek: "jugadores activos esta semana",
    launched: "partidas iniciadas",
    hours: "horas jugadas",
    downloads: "descargas",
  },
  sendToPc: { send: "Enviar Kuro a mi PC", copied: "Enlace copiado" },
  features: {
    library: {
      title: "Una sola biblioteca de PC",
      paragraphs: [
        "Kuro detecta automáticamente los juegos instalados de Steam, Epic Games, Riot Games (VALORANT, League of Legends, TFT, LoR, 2XKO), Battle.net (Overwatch 2, Call of Duty, Diablo IV, WoW, Hearthstone), Ubisoft Connect, EA App, GOG Galaxy y Xbox / Microsoft Store. También puedes añadir a mano tus juegos .exe.",
        "Inicio con 1 clic, detección en tiempo real del juego abierto, cierre limpio de procesos, hasta 16 favoritos en la barra superior, fondos HD en pase de imágenes y fichas completas con notas de Metacritic y rareza mundial de los logros de Steam.",
      ],
      cta: "Leer la guía de la biblioteca",
      alt: "Biblioteca de Kuro: cuadrícula de portadas con un filtro por tienda y colecciones",
      caption: "Biblioteca de PC unificada — Filtros por tienda, orden instantáneo y favoritos",
    },
    boost: {
      title: "Kuro Boost automático",
      paragraphs: [
        "Antes de iniciar un juego, Kuro le asigna la tarjeta gráfica dedicada y pone Windows en modo Mejor rendimiento cuando el PC está enchufado. Todo vuelve a su estado al salir, o en el siguiente inicio si Kuro se cortó.",
        "Mientras juegas, las aplicaciones en segundo plano (navegadores, launchers inactivos, Spotify, OneDrive, programas RGB) pasan a prioridad baja y al modo de eficiencia de Windows. El juego, el audio, el antitrampas y el chat de voz no se tocan nunca. Salud gaming muestra qué frena tus juegos en Windows, y cada juego puede tener su propio límite de FPS en tarjetas NVIDIA.",
      ],
      cta: "Leer la guía de Kuro Boost",
      alt: "Panel de Kuro Boost con el estado en directo de CPU, memoria, energía y aplicaciones en segundo plano",
      caption: "Kuro Boost — Gráfica dedicada, modo de energía y aplicaciones en segundo plano frenadas",
    },
    replay: {
      title: "Repetición instantánea por GPU y clips automáticos",
      paragraphs: [
        "Los últimos segundos de juego se guardan en un búfer codificado directamente en tu tarjeta gráfica (NVENC / AMF / QuickSync) en H.264, HEVC o AV1, hasta 60 FPS. Con atajos globales (F9 clip, F8 captura, F10 marcador) y micrófono con reducción de ruido.",
        "Los clips se activan solos en tus mejores momentos: logros de Steam desbloqueados, Game State Integration de CS2 y Dota 2, API Live Client de League of Legends y lectura de pantalla de Windows en otros juegos (bajas, aces, victorias). Al cerrar el juego, Kuro Reel monta los mejores en un vídeo vertical, al ritmo de tu música si eliges una canción. Los clips funcionan en Windows, y en Linux con X11.",
      ],
      cta: "Leer la guía de la repetición instantánea",
      alt: "Galería de clips de Kuro con clips automáticos, capturas y filtros por juego",
      caption: "Repetición instantánea por GPU — Búfer AV1 a 60 FPS y clips automáticos",
    },
    stats: {
      title: "Estadísticas y Wrapped mensual",
      paragraphs: [
        "Tiempo de juego preciso: combina los datos de Steam con las sesiones registradas en directo en Epic Games, Riot Games, Battle.net y tus juegos .exe.",
        "Gráficos interactivos: mapa de actividad, reparto por juego y plataforma, récords de sesión, rachas y un resumen mensual («Wrapped») con tu juego n.º 1, la evolución respecto al mes anterior, un podio animado, tu franja horaria favorita y tu sesión más larga. También tienes una imagen con el resumen de tu semana, lista para compartir.",
      ],
      cta: "Leer la guía de estadísticas",
      alt: "Resumen mensual Wrapped de Kuro y mapa de actividad",
      caption: "Estadísticas avanzadas — Resumen mensual Wrapped y mapa de actividad anual",
    },
    social: {
      title: "Estado de Discord y amigos",
      paragraphs: [
        "Estado de Discord nativo, sin dependencias externas: muestra «Jugando a Kuro» en el launcher y pasa a «Jugando a <nombre del juego>» con un cronómetro en directo en cuanto abres un juego.",
        "Ten a la vista a tus amigos de Steam conectados y personaliza tu perfil: nombre, avatar, banner, color del anillo y estado.",
      ],
      cta: "Leer la guía del estado de Discord",
      alt: "Lista de amigos de Kuro con el juego al que juega cada amigo de Steam",
      caption: "Estado de Discord nativo — Perfil personalizable y amigos de Steam en directo",
    },
  },
  ecosystem: {
    heading: "Launchers de PC compatibles y arquitectura",
    cards: {
      steam: { category: "Guía · Steam", title: "Detección VDF, logros mundiales y amigos en directo" },
      riot: { category: "Guía · Riot Games", title: "VALORANT, LoL, TFT, LoR y 2XKO" },
      "battlenet-epic": { category: "Guía · Battle.net y Epic", title: "Overwatch 2, CoD, Diablo IV y Epic" },
      "multi-store": { category: "Guía · Más launchers", title: "Ubisoft, EA, GOG, Xbox y .exe locales" },
      "tauri-rust": { category: "Arquitectura · Rust", title: "Tauri v2 + Rust · Nativo y ultraligero" },
    },
    viewAll: "Todos los artículos (en inglés)",
  },
  faq: {
    heading: "Preguntas sobre Kuro",
    intro: "Todo lo que nos preguntan antes de pasarse a un launcher todo en uno.",
    items: [
      {
        question: "¿Kuro es gratis?",
        answer:
          "Sí. Kuro se descarga y se usa gratis. Funciona en local en tu PC, se distribuye en las releases de GitHub y se actualiza solo en segundo plano.",
      },
      {
        question: "¿Es seguro Kuro Launcher? ¿Por qué Windows muestra un aviso?",
        answer:
          "Todo el código fuente de Kuro es público en GitHub y GitHub Actions genera cada instalador a partir de él. El instalador de Windows aún no tiene firma de código, y Windows SmartScreen muestra «Windows protegió su PC» con cualquier aplicación nueva sin firmar. Haz clic en Más información y luego en Ejecutar de todas formas. La firma de las actualizaciones se comprueba antes de instalarlas.",
      },
      {
        question: "¿Kuro recopila datos?",
        answer:
          "Kuro no necesita cuenta, y tu biblioteca, tus clips y tus ajustes se quedan en tu PC. Envía estadísticas de uso solo si dices que sí cuando lo pregunta: un identificador de instalación aleatorio, la versión, el sistema, el canal de actualización, los juegos iniciados, el tiempo de juego y el número de clips. El servidor añade tu país y nunca guarda tu dirección IP. Puedes cambiar de opinión en Ajustes → Avanzado. Los contadores en directo de esta web salen de esas estadísticas.",
      },
      {
        question: "¿Qué launchers y tiendas admite Kuro?",
        answer:
          "Steam, Epic Games, Riot Games (VALORANT, League of Legends, TFT), Battle.net, Ubisoft Connect, EA App, GOG, Xbox / Microsoft Store, Rockstar Games Launcher, Roblox (también Bloxstrap y Fishstrap), RecompLauncher y Prism Launcher. También puedes añadir a mano cualquier juego .exe.",
      },
      {
        question: "¿Kuro funciona en Linux y macOS?",
        answer:
          "Sí. Kuro funciona en Windows 10/11, macOS y Linux (AppImage, .deb y .rpm). En Linux encuentra los juegos de Steam (también con Proton) y los instalados con Heroic o Legendary; en macOS admite Steam, Epic Games, RecompLauncher y Prism Launcher. Los clips y la repetición instantánea funcionan en Windows, y en Linux con X11 (no Wayland); en macOS, Kuro solo hace capturas de pantalla.",
      },
      {
        question: "¿Cómo funcionan los clips automáticos de Kuro?",
        answer:
          "Kuro guarda los últimos segundos de juego en un búfer en la tarjeta gráfica. Cuando consigues una baja, espera unos segundos a la siguiente y guarda un solo clip con el nombre del mejor momento: Double, Triple, Quadra Kill o ACE. Lee el registro de bajas de VALORANT, la Game State Integration de CS2 y Dota 2 y la API Live Client de League of Legends, además de las repeticiones que guarda Fortnite al terminar la partida.",
      },
      {
        question: "¿Puede Kuro sustituir a un programa de clips o de grabación?",
        answer:
          "Para la mayoría de jugadores, sí. Kuro incluye clips automáticos al estilo de Medal y una repetición instantánea codificada por hardware (NVENC, AMF o Quick Sync) que mantiene las imágenes en la tarjeta gráfica, así que grabar apenas consume CPU.",
      },
      {
        question: "¿Kuro Boost aumenta de verdad los FPS?",
        answer:
          "Kuro Boost elimina lo que frena un juego: le asigna la tarjeta gráfica dedicada antes de iniciarlo, pone Windows en modo Mejor rendimiento si está enchufado y baja la prioridad de las aplicaciones en segundo plano. Todo vuelve a su estado al salir, o en el siguiente inicio si Kuro se cortó. Nunca toca el antitrampas, el audio ni el chat de voz.",
      },
      {
        question: "¿Cuánta RAM usa Kuro?",
        answer:
          "Unos 45 MB en reposo. Kuro está creado con Tauri v2 y Rust y usa la WebView del sistema en lugar de incluir un navegador Chromium completo como los launchers de Electron.",
      },
      {
        question: "¿Es Kuro una alternativa a Playnite o GOG Galaxy?",
        answer:
          "Kuro cumple la misma función: reunir todas las tiendas en una biblioteca. Además añade clips automáticos, repetición instantánea por GPU, Kuro Boost, estadísticas de juego con un Wrapped mensual y estado de Discord.",
      },
      {
        question: "¿Kuro Launcher es de Kuro Games?",
        answer:
          "No. Kuro Launcher es un launcher de juegos de PC independiente, con código fuente público y sin relación con Kuro Games, el estudio de Wuthering Waves y Punishing: Gray Raven. Para jugar a sus juegos, usa el launcher oficial de Kuro Games o Steam; los juegos instalados con Steam aparecen en Kuro Launcher junto al resto de tu biblioteca.",
      },
    ],
  },
  pillars: {
    heading: "Todo tu espacio gaming, en local.",
    text: "Creado de forma nativa para Windows, macOS y Linux con Tauri v2 (Rust), React y Framer Motion: ventana sin marco, pantalla de carga animada, desplazamiento suave y 4 paletas oscuras con imágenes HD tras cristal esmerilado.",
    items: [
      "Reúne todos tus launchers de PC en segundos.",
      "Mejora tus FPS y captura tus mejores momentos sin pensarlo.",
      "Explora tus estadísticas, tu Wrapped mensual y tus amigos en directo.",
    ],
  },
  cta: { badge: "100 % local · Windows, macOS y Linux", heading: "¿Listo para usar Kuro?" },
  footer: {
    palette: "Color de acento de Kuro",
    product: "Producto",
    productLinks: "Enlaces del producto",
    library: "Biblioteca unificada",
    allArticles: "Todos los artículos",
    blogLinks: "Enlaces del blog",
    replay: "Repetición instantánea por GPU",
    wrapped: "Wrapped mensual",
    allGames: "Todos tus juegos en un launcher",
    guides: "Guías prácticas",
    community: "Comunidad",
    communityLinks: "Enlaces de la comunidad",
    joinDiscord: "Únete al Discord",
    kofi: "Apoya a Kuro en Ko-fi",
    github: "Repositorio de GitHub",
    release: "Última versión",
    languages: "Idiomas",
    privacy: "Privacidad",
  },
  modal: {
    title: "Descargar Kuro",
    subtitle: "Windows, macOS y Linux · Tauri v2 (Rust)",
    close: "Cerrar la ventana de descarga",
    phoneBefore: "Kuro es una aplicación de escritorio para Windows, macOS y Linux. Abre",
    phoneAfter: "en tu ordenador para instalarla.",
    installer: "Instalador .EXE",
    windows: "Kuro para Windows (.exe)",
    mac: "Kuro para macOS (.dmg)",
    linux: "Kuro para Linux",
    ramTitle: "Memoria usada en reposo",
    ramNote: "~10 veces más ligero que Electron",
    ramOthers: "Launchers típicos de Electron",
    footer: "100 % local · Código público en GitHub",
  },
  help: {
    close: "Cerrar",
    windows: {
      title: "Ha empezado la descarga para Windows",
      steps: [
        "Abre Kuro-Windows-Setup.exe desde tus descargas.",
        "Si Windows muestra «Windows protegió su PC», haz clic en Más información y luego en Ejecutar de todas formas. El código fuente de Kuro es público en GitHub, pero el instalador aún no está firmado.",
        "Kuro encuentra solo tus juegos de Steam, Epic, Xbox, Battle.net y Riot.",
      ],
    },
    macos: {
      title: "Ha empezado la descarga para macOS",
      steps: [
        "Abre Kuro-macOS.dmg y arrastra Kuro a Aplicaciones.",
        "Si macOS no deja abrir Kuro, ve a Ajustes del Sistema → Privacidad y seguridad y haz clic en Abrir igualmente.",
        "Inicia Kuro: encuentra tus juegos de Steam, Epic y Prism Launcher.",
      ],
    },
    linux: {
      title: "Ha empezado la descarga para Linux",
      steps: [
        "Haz ejecutable la AppImage: chmod +x Kuro-Linux.AppImage",
        "Ábrela. Después se actualiza sola.",
        "¿Prefieres un paquete? Las versiones .deb y .rpm están en la página de releases de GitHub.",
      ],
    },
  },
  consent: {
    title: "¿Nos ayudas a mejorar la web?",
    text: "Si aceptas, Microsoft Clarity graba tu visita (páginas, clics, desplazamiento) e instala cookies. La web funciona igual si lo rechazas.",
    refuse: "Rechazar",
    accept: "Aceptar",
    change: "Grabación de visitas",
  },
  lightboxClose: "Cerrar la vista previa",
};
