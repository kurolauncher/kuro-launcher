import type { Messages } from "./en";

export const fr: Messages = {
  seo: {
    title: "Kuro Launcher : tous vos jeux PC dans un launcher gratuit",
    description:
      "Tous vos jeux Steam, Epic, Riot, Battle.net, Xbox, GOG, EA et Ubisoft dans un seul launcher gratuit pour Windows, macOS et Linux, avec clips automatiques.",
    softwareDescription:
      "Launcher de jeux PC gratuit et léger, développé avec Tauri v2 (Rust) pour Windows, macOS et Linux : toutes vos boutiques dans une seule bibliothèque, clips automatiques, replay instantané GPU, Kuro Boost, statistiques de jeu et statut Discord.",
  },
  nav: {
    label: "Navigation principale",
    library: "Bibliothèque",
    replay: "Replay instantané",
    download: "Télécharger",
    openMenu: "Ouvrir le menu",
    closeMenu: "Fermer le menu",
    language: "Langue",
    discord: "Rejoindre Kuro sur Discord",
    kofi: "Soutenir Kuro sur Ko-fi",
    github: "Kuro sur GitHub",
  },
  hero: {
    badge: "Nouveau",
    announcement: "Kuro 2.1 : vos meilleurs clips en vidéo verticale",
    title: "Découvrez Kuro Launcher",
    subtitle: "Le launcher gratuit pour tous vos jeux PC, avec clips automatiques.",
    native: "Natif en Rust.",
    light: "Ultra-léger. Sans compte.",
    download: "Télécharger Kuro",
    downloadMac: "Télécharger pour macOS",
    downloadLinux: "Télécharger pour Linux",
    chooseFormat: "Choisir le format de téléchargement",
    platforms: "Windows, macOS et Linux",
    linuxNote: "x86_64 · aussi en .deb et .rpm",
    ram: "Comparatif RAM et détails",
    ramNote: "44,8 Mo contre 480 Mo sous Electron",
    explore: "Voir les fonctionnalités",
    imageAlt: "Écran d'accueil du launcher Kuro avec le visuel d'ELDEN RING, le bouton Jouer et les jeux récents",
    imageCaption: "Kuro Desktop — Accueil avec visuels HD, lancement en un clic et jeux récents",
    expand: "Agrandir",
  },
  stats: {
    label: "Kuro en chiffres",
    playingNow: "joueurs en jeu",
    activeToday: "joueurs actifs aujourd'hui",
    activeWeek: "joueurs actifs cette semaine",
    launched: "parties lancées",
    hours: "heures de jeu",
    downloads: "téléchargements",
  },
  sendToPc: { send: "Envoyer Kuro sur mon PC", copied: "Lien copié" },
  features: {
    library: {
      title: "Une seule bibliothèque PC",
      paragraphs: [
        "Kuro détecte automatiquement les jeux installés depuis Steam, Epic Games, Riot Games (VALORANT, League of Legends, TFT, LoR, 2XKO), Battle.net (Overwatch 2, Call of Duty, Diablo IV, WoW, Hearthstone), Ubisoft Connect, EA App, GOG Galaxy et Xbox / Microsoft Store. Vous pouvez aussi ajouter vos jeux .exe à la main.",
        "Lancement en 1 clic, détection en temps réel du jeu en cours, fermeture propre des processus, jusqu'à 16 favoris dans la barre du haut, diaporamas de visuels HD et fiches de jeu complètes avec notes Metacritic et rareté mondiale des succès Steam.",
      ],
      cta: "Lire le guide de la bibliothèque",
      alt: "Bibliothèque Kuro : grille de jaquettes avec un filtre par boutique et des collections",
      caption: "Bibliothèque PC unifiée — Filtres par boutique, tri instantané et favoris",
    },
    boost: {
      title: "Kuro Boost automatique",
      paragraphs: [
        "Avant le lancement d'un jeu, Kuro lui attribue la carte graphique dédiée et passe Windows en mode Meilleures performances quand le PC est branché sur secteur. Tout est rétabli quand vous quittez, ou au démarrage suivant si Kuro a été coupé.",
        "Pendant que vous jouez, les applis en arrière-plan (navigateurs, launchers inactifs, Spotify, OneDrive, logiciels RGB) passent en priorité basse et en mode d'efficacité Windows. Le jeu, le son, l'anti-triche et le chat vocal ne sont jamais touchés. Santé Gaming montre ce qui freine vos jeux dans Windows, et chaque jeu peut avoir sa propre limite de FPS sur les cartes NVIDIA.",
      ],
      cta: "Lire le guide de Kuro Boost",
      alt: "Panneau Kuro Boost avec l'état en direct du processeur, de la mémoire, de l'alimentation et des applis en arrière-plan",
      caption: "Kuro Boost — Carte graphique dédiée, mode d'alimentation et applis en arrière-plan freinées",
    },
    replay: {
      title: "Replay instantané GPU et clips automatiques",
      paragraphs: [
        "Les dernières secondes de jeu sont gardées en mémoire et encodées directement par votre carte graphique (NVENC / AMF / QuickSync) en H.264, HEVC ou AV1, jusqu'à 60 FPS. Raccourcis globaux (F9 clip, F8 capture, F10 marque-page) et micro avec réduction de bruit.",
        "Les clips se déclenchent tout seuls sur vos temps forts : succès Steam débloqués, Game State Integration de CS2 et Dota 2, API Live Client de League of Legends et lecture de l'écran par Windows (kills, aces, victoires). Quand vous fermez le jeu, Kuro Reel monte les meilleurs en une vidéo verticale, au rythme de votre musique si vous en choisissez une. Les clips fonctionnent sur Windows, et sur Linux avec X11.",
      ],
      cta: "Lire le guide du replay instantané",
      alt: "Galerie de clips Kuro avec clips automatiques, captures et filtres par jeu",
      caption: "Replay instantané GPU — Mémoire tampon AV1 à 60 FPS et clips automatiques",
    },
    stats: {
      title: "Statistiques et Wrapped mensuel",
      paragraphs: [
        "Un temps de jeu précis, qui combine les données de Steam et les sessions suivies en direct sur Epic Games, Riot Games, Battle.net et vos jeux .exe.",
        "Graphiques interactifs : calendrier d'activité, répartition par jeu et par plateforme, records de session, séries de jours, et un récap mensuel (« Wrapped ») avec votre jeu n° 1, l'évolution par rapport au mois précédent, un podium animé, votre créneau favori et votre plus longue session. Une image récap de votre semaine est aussi prête à partager.",
      ],
      cta: "Lire le guide des statistiques",
      alt: "Récap mensuel Wrapped de Kuro et calendrier d'activité",
      caption: "Statistiques avancées — Récap mensuel Wrapped et calendrier d'activité annuel",
    },
    social: {
      title: "Statut Discord et amis",
      paragraphs: [
        "Un statut Discord natif, sans aucune dépendance externe : il affiche « Joue à Kuro » dans le launcher, puis « Joue à <nom du jeu> » avec un chrono en direct dès qu'un jeu démarre.",
        "Gardez un œil sur vos amis Steam en ligne et personnalisez votre profil : pseudo, avatar, bannière, couleur de l'anneau et statut.",
      ],
      cta: "Lire le guide du statut Discord",
      alt: "Liste d'amis Kuro avec le jeu auquel joue chaque ami Steam",
      caption: "Statut Discord natif et social — Profil personnalisable et amis Steam en direct",
    },
  },
  ecosystem: {
    heading: "Launchers PC pris en charge et architecture",
    cards: {
      steam: { category: "Guide · Steam", title: "Détection VDF, succès mondiaux et amis en direct" },
      riot: { category: "Guide · Riot Games", title: "VALORANT, LoL, TFT, LoR et 2XKO" },
      "battlenet-epic": { category: "Guide · Battle.net et Epic", title: "Overwatch 2, CoD, Diablo IV et Epic" },
      "multi-store": { category: "Guide · Multi-launchers", title: "Ubisoft, EA, GOG, Xbox et .exe locaux" },
      "tauri-rust": { category: "Architecture · Rust", title: "Tauri v2 + Rust · Natif et ultra-léger" },
    },
    viewAll: "Tous les articles (en anglais)",
  },
  faq: {
    heading: "Vos questions sur Kuro",
    intro: "Tout ce qu'on nous demande avant de passer à un launcher tout-en-un.",
    items: [
      {
        question: "Kuro est-il gratuit ?",
        answer:
          "Oui. Kuro est gratuit à télécharger et à utiliser. Il tourne en local sur votre PC, est distribué via les releases GitHub et se met à jour tout seul en arrière-plan.",
      },
      {
        question: "Kuro Launcher est-il sûr ? Pourquoi Windows affiche-t-il un avertissement ?",
        answer:
          "Tout le code source de Kuro est public sur GitHub et chaque installateur est généré à partir de ce code par GitHub Actions. L'installateur Windows n'a pas encore de signature de code, et Windows SmartScreen affiche « Windows a protégé votre ordinateur » pour toute nouvelle application non signée. Cliquez sur Informations complémentaires, puis sur Exécuter quand même. La signature des mises à jour est vérifiée avant leur installation.",
      },
      {
        question: "Kuro collecte-t-il des données ?",
        answer:
          "Kuro ne demande aucun compte, et votre bibliothèque, vos clips et vos réglages restent sur votre PC. Il envoie des statistiques d'utilisation seulement si vous dites oui quand il le demande : un identifiant d'installation aléatoire, la version, le système, le canal de mise à jour, les jeux lancés, le temps de jeu et le nombre de clips. Le serveur ajoute votre pays et n'enregistre jamais votre adresse IP. Vous pouvez changer d'avis dans Paramètres → Avancé. Les compteurs en direct de ce site viennent de ces statistiques.",
      },
      {
        question: "Quels launchers et boutiques Kuro prend-il en charge ?",
        answer:
          "Steam, Epic Games, Riot Games (VALORANT, League of Legends, TFT), Battle.net, Ubisoft Connect, EA App, GOG, Xbox / Microsoft Store, Rockstar Games Launcher, Roblox (Bloxstrap et Fishstrap aussi), RecompLauncher et Prism Launcher. Vous pouvez aussi ajouter n'importe quel jeu .exe à la main.",
      },
      {
        question: "Kuro fonctionne-t-il sur Linux et macOS ?",
        answer:
          "Oui. Kuro fonctionne sur Windows 10/11, macOS et Linux (AppImage, .deb et .rpm). Sur Linux, il trouve les jeux Steam (Proton compris) et ceux installés avec Heroic ou Legendary ; sur macOS, il prend en charge Steam, Epic Games, RecompLauncher et Prism Launcher. Les clips et le replay instantané fonctionnent sur Windows, et sur Linux avec X11 (pas Wayland) ; sur macOS, Kuro prend seulement des captures d'écran.",
      },
      {
        question: "Comment fonctionnent les clips automatiques de Kuro ?",
        answer:
          "Kuro garde les dernières secondes de jeu dans une mémoire tampon sur la carte graphique. Quand vous faites un kill, il attend le suivant quelques secondes, puis enregistre un seul clip nommé d'après le meilleur moment : Double, Triple, Quadra Kill ou ACE. Il lit le kill feed de VALORANT, la Game State Integration de CS2 et Dota 2 et l'API Live Client de League of Legends, ainsi que les rediffusions enregistrées par Fortnite une fois la partie finie.",
      },
      {
        question: "Kuro peut-il remplacer un logiciel de clips ou d'enregistrement ?",
        answer:
          "Pour la plupart des joueurs, oui. Kuro intègre des clips automatiques façon Medal et un replay instantané encodé par le matériel (NVENC, AMF ou Quick Sync) qui garde les images sur la carte graphique : l'enregistrement sollicite très peu le processeur.",
      },
      {
        question: "Kuro Boost augmente-t-il vraiment les FPS ?",
        answer:
          "Kuro Boost retire ce qui freine un jeu : il lui attribue la carte graphique dédiée avant le lancement, passe Windows en mode Meilleures performances sur secteur et baisse la priorité des applis en arrière-plan. Tout est rétabli quand vous quittez, ou au démarrage suivant si Kuro a été coupé. Il ne touche jamais à l'anti-triche, au son ni au chat vocal.",
      },
      {
        question: "Combien de RAM Kuro utilise-t-il ?",
        answer:
          "Environ 45 Mo au repos. Kuro est développé avec Tauri v2 et Rust et utilise la WebView du système, au lieu d'embarquer un navigateur Chromium complet comme les launchers Electron.",
      },
      {
        question: "Kuro est-il une alternative à Playnite ou GOG Galaxy ?",
        answer:
          "Kuro joue le même rôle : réunir toutes vos boutiques dans une seule bibliothèque. Il y ajoute les clips automatiques, le replay instantané GPU, Kuro Boost, des statistiques de jeu avec un Wrapped mensuel et le statut Discord.",
      },
      {
        question: "Kuro Launcher est-il développé par Kuro Games ?",
        answer:
          "Non. Kuro Launcher est un launcher de jeux PC indépendant, au code source public, sans lien avec Kuro Games, le studio de Wuthering Waves et Punishing: Gray Raven. Pour jouer à leurs jeux, utilisez le launcher officiel de Kuro Games ou Steam ; les jeux installés via Steam apparaissent dans Kuro Launcher avec le reste de votre bibliothèque.",
      },
    ],
  },
  pillars: {
    heading: "Tout votre gaming, en local.",
    text: "Développé en natif pour Windows, macOS et Linux avec Tauri v2 (Rust), React et Framer Motion : fenêtre sans bordure, écran de chargement animé, défilement fluide et 4 palettes sombres avec diaporamas de visuels HD en verre dépoli.",
    items: [
      "Réunissez tous vos launchers PC en quelques secondes.",
      "Boostez vos FPS et capturez vos temps forts sans y penser.",
      "Explorez vos stats, votre Wrapped mensuel et vos amis en direct.",
    ],
  },
  cta: { badge: "100 % local · Windows, macOS et Linux", heading: "Prêt à essayer Kuro ?" },
  footer: {
    palette: "Couleur d'accent de Kuro",
    product: "Produit",
    productLinks: "Liens produit",
    library: "Bibliothèque unifiée",
    allArticles: "Tous les articles",
    blogLinks: "Liens du blog",
    replay: "Replay instantané GPU",
    wrapped: "Wrapped mensuel",
    allGames: "Tous vos jeux dans un launcher",
    guides: "Guides pratiques",
    community: "Communauté",
    communityLinks: "Liens de la communauté",
    joinDiscord: "Rejoindre le Discord",
    kofi: "Soutenir Kuro sur Ko-fi",
    github: "Dépôt GitHub",
    release: "Dernière version",
    languages: "Langues",
    privacy: "Confidentialité",
  },
  modal: {
    title: "Télécharger Kuro",
    subtitle: "Windows, macOS et Linux · Tauri v2 (Rust)",
    close: "Fermer la fenêtre de téléchargement",
    phoneBefore: "Kuro est une application pour Windows, macOS et Linux. Ouvrez",
    phoneAfter: "sur votre ordinateur pour l'installer.",
    installer: "Installateur .EXE",
    windows: "Kuro pour Windows (.exe)",
    mac: "Kuro pour macOS (.dmg)",
    linux: "Kuro pour Linux",
    ramTitle: "Mémoire utilisée au repos",
    ramNote: "~10 fois plus léger qu'Electron",
    ramOthers: "Launchers Electron classiques",
    footer: "100 % local · Code public sur GitHub",
  },
  help: {
    close: "Fermer",
    windows: {
      title: "Le téléchargement pour Windows a commencé",
      steps: [
        "Ouvrez Kuro-Windows-Setup.exe depuis vos téléchargements.",
        "Si Windows affiche « Windows a protégé votre ordinateur », cliquez sur Informations complémentaires, puis sur Exécuter quand même. Le code source de Kuro est public sur GitHub, mais l'installateur n'est pas encore signé.",
        "Kuro trouve tout seul vos jeux Steam, Epic, Xbox, Battle.net et Riot.",
      ],
    },
    macos: {
      title: "Le téléchargement pour macOS a commencé",
      steps: [
        "Ouvrez Kuro-macOS.dmg et glissez Kuro dans Applications.",
        "Si macOS refuse d'ouvrir Kuro, allez dans Réglages Système → Confidentialité et sécurité et cliquez sur Ouvrir quand même.",
        "Lancez Kuro : il retrouve vos jeux Steam, Epic et Prism Launcher.",
      ],
    },
    linux: {
      title: "Le téléchargement pour Linux a commencé",
      steps: [
        "Rendez l'AppImage exécutable : chmod +x Kuro-Linux.AppImage",
        "Lancez-la. Elle se met ensuite à jour toute seule.",
        "Vous préférez un paquet ? Les versions .deb et .rpm sont sur la page de release GitHub.",
      ],
    },
  },
  consent: {
    title: "Nous aider à améliorer le site ?",
    text: "Si vous acceptez, Microsoft Clarity enregistre votre visite (pages, clics, défilement) et dépose des cookies. Le site fonctionne aussi bien si vous refusez.",
    refuse: "Refuser",
    accept: "Accepter",
    change: "Enregistrement des visites",
  },
  lightboxClose: "Fermer l'aperçu",
};
