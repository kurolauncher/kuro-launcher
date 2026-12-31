import { HOME_FAQ, type FaqItem } from "../data/faq";

interface FeatureText {
  title: string;
  paragraphs: string[];
  cta: string;
  alt: string;
  caption: string;
}

interface CardText {
  category: string;
  title: string;
}

interface HelpText {
  title: string;
  steps: string[];
}

export type FeatureId = "library" | "boost" | "replay" | "stats" | "social";
export type CardId = "steam" | "riot" | "battlenet-epic" | "multi-store" | "tauri-rust";

export interface Messages {
  seo: { title: string; description: string; softwareDescription: string };
  nav: {
    label: string;
    library: string;
    replay: string;
    download: string;
    openMenu: string;
    closeMenu: string;
    language: string;
    discord: string;
    kofi: string;
    github: string;
  };
  hero: {
    badge: string;
    announcement: string;
    title: string;
    subtitle: string;
    native: string;
    light: string;
    download: string;
    downloadMac: string;
    downloadLinux: string;
    chooseFormat: string;
    platforms: string;
    linuxNote: string;
    ram: string;
    ramNote: string;
    explore: string;
    imageAlt: string;
    imageCaption: string;
    expand: string;
  };
  stats: {
    label: string;
    playingNow: string;
    activeToday: string;
    activeWeek: string;
    launched: string;
    hours: string;
    downloads: string;
  };
  sendToPc: { send: string; copied: string };
  features: Record<FeatureId, FeatureText>;
  ecosystem: { heading: string; cards: Record<CardId, CardText>; viewAll: string };
  faq: { heading: string; intro: string; items: FaqItem[] };
  pillars: { heading: string; text: string; items: string[] };
  cta: { badge: string; heading: string };
  footer: {
    palette: string;
    product: string;
    productLinks: string;
    library: string;
    allArticles: string;
    blogLinks: string;
    replay: string;
    wrapped: string;
    allGames: string;
    guides: string;
    community: string;
    communityLinks: string;
    joinDiscord: string;
    kofi: string;
    github: string;
    release: string;
    languages: string;
    privacy: string;
  };
  modal: {
    title: string;
    subtitle: string;
    close: string;
    /** Text around the site address, shown on phones */
    phoneBefore: string;
    phoneAfter: string;
    installer: string;
    windows: string;
    mac: string;
    linux: string;
    ramTitle: string;
    ramNote: string;
    ramOthers: string;
    footer: string;
  };
  help: { close: string; windows: HelpText; macos: HelpText; linux: HelpText };
  /** Asked before Microsoft Clarity loads; `change` is the footer link that reopens it. */
  consent: { title: string; text: string; refuse: string; accept: string; change: string };
  lightboxClose: string;
}

export const en: Messages = {
  seo: {
    title: "Kuro Launcher: Free All-in-One PC Game Launcher & Auto-Clips",
    description:
      "Every game from Steam, Epic, Riot, Battle.net, Xbox, GOG, EA & Ubisoft in one free launcher for Windows, macOS & Linux, with auto-clips, GPU replay & FPS boost.",
    softwareDescription:
      "Free, lightweight PC game launcher built with Tauri v2 (Rust) for Windows, macOS and Linux: every store in one library, Medal-style auto-clips, zero-copy GPU instant replay, Kuro Boost, playtime stats and Discord Rich Presence.",
  },
  nav: {
    label: "Primary navigation",
    library: "Library",
    replay: "Instant Replay",
    download: "Download",
    openMenu: "Open menu",
    closeMenu: "Close menu",
    language: "Language",
    discord: "Join Kuro on Discord",
    kofi: "Support Kuro on Ko-fi",
    github: "Kuro on GitHub",
  },
  hero: {
    badge: "New",
    announcement: "Kuro 2.1: a vertical video of your best clips",
    title: "Meet Kuro Launcher",
    subtitle: "The free all-in-one PC game launcher, with auto-clips.",
    native: "Native Rust.",
    light: "Ultra-light. No account.",
    download: "Download Kuro",
    downloadMac: "Download for macOS",
    downloadLinux: "Download for Linux",
    chooseFormat: "Choose download format",
    platforms: "Windows, macOS & Linux",
    linuxNote: "x86_64 · also .deb & .rpm",
    ram: "RAM Comparison & Specs",
    ramNote: "44.8 MB vs 480 MB Electron",
    explore: "Explore features",
    imageAlt: "Kuro Desktop game launcher home screen with ELDEN RING artwork, a Play button and recently played games",
    imageCaption: "Kuro Desktop — Home screen with HD artwork, one-click Play and recently played games",
    expand: "Expand",
  },
  stats: {
    label: "Kuro in numbers",
    playingNow: "playing right now",
    activeToday: "players active today",
    activeWeek: "players active this week",
    launched: "games launched",
    hours: "hours played",
    downloads: "downloads",
  },
  sendToPc: { send: "Send Kuro to my PC", copied: "Link copied" },
  features: {
    library: {
      title: "Unified PC Library",
      paragraphs: [
        "Automatically detects installed games from Steam, Epic Games, Riot Games (VALORANT, League of Legends, TFT, LoR, 2XKO), Battle.net (Overwatch 2, Call of Duty, Diablo IV, WoW, Hearthstone), Ubisoft Connect, EA App, GOG Galaxy, Xbox / Microsoft Store, plus manual local .exe games.",
        "1-click launching, real-time running game detection, clean process termination, up to 16 quick favorites in the top bar, randomized HD backdrop slideshows, and full Game Dossiers with Metacritic scores and global Steam achievement rarity.",
      ],
      cta: "Read the Library guide",
      alt: "Kuro library: cover grid with a filter for each store and collections",
      caption: "Unified PC Library — Multi-store filters, instant sorting, and favorites",
    },
    boost: {
      title: "Automatic Kuro Boost",
      paragraphs: [
        "Before a game starts, Kuro assigns it the dedicated GPU and switches Windows to Best performance mode when your PC is plugged in. Everything is restored when you quit, or at the next start if Kuro was cut off.",
        "Background apps (browsers, idle launchers, Spotify, OneDrive, RGB tools) get a lower priority and Windows efficiency mode while you play, but the game, audio, anti-cheat and voice chat are never touched. Gaming Health shows what in Windows holds your games back, and each game can have its own FPS limit on NVIDIA cards.",
      ],
      cta: "Read the Kuro Boost guide",
      alt: "Kuro Boost panel with live CPU, memory, power and background app status",
      caption: "Kuro Boost — dedicated GPU, power mode and background apps held back",
    },
    replay: {
      title: "GPU Instant Replay & Auto-Clips",
      paragraphs: [
        "Background circular buffer encoded directly on your GPU (NVENC / AMF / QuickSync) using H.264, HEVC, or AV1 up to 60 FPS, with global hotkeys (F9 clip, F8 screenshot, F10 bookmark) and noise-suppressed microphone capture.",
        "Smart Auto-Clips trigger automatically on highlights: unlocked Steam achievements, CS2 & Dota 2 Game State Integration, League of Legends Live Client API, and native Windows OCR (WinRT) across games (kills, aces, victories). When you close the game, Kuro Reel cuts the best ones into a vertical video, on the beat of your music if you pick a track. Clips work on Windows, and on Linux with X11.",
      ],
      cta: "Read the Instant Replay guide",
      alt: "Kuro clips gallery with auto-clips, screenshots and filters by game",
      caption: "GPU Instant Replay — Circular AV1 60 FPS buffer and smart Auto-Clips",
    },
    stats: {
      title: "Advanced Stats & Monthly Wrapped",
      paragraphs: [
        "Accurate playtime tracking combining Steam data with live-tracked sessions across Epic Games, Riot Games, Battle.net, and local .exe titles.",
        "Interactive charts: activity heatmap, game and platform breakdowns, session records, streaks, and a Monthly Recap ('Wrapped') card highlighting your #1 game, month-over-month delta, animated Top 3 podium, favorite time slot, and longest session. A recap image of your week is ready to share too.",
      ],
      cta: "Read the Stats guide",
      alt: "Kuro Monthly Wrapped recap and activity heatmap screenshot",
      caption: "Advanced Stats — Monthly Wrapped recap and annual activity heatmap",
    },
    social: {
      title: "Discord Rich Presence & Social",
      paragraphs: [
        "Native Discord Rich Presence built over local IPC with zero external dependencies: automatically shows 'Playing Kuro · In Kuro' in the launcher, then switches to 'Playing <Game Name>' with a live session timer as soon as a game runs.",
        "Keep an eye on your real-time online Steam friends dock and customize your profile via a clean pop-up: display name, avatar, banner, accent ring color, and custom status.",
      ],
      cta: "Read the Discord RPC guide",
      alt: "Kuro friends list with the game each Steam friend is playing",
      caption: "Native Discord RPC & Social — Profile customization and live Steam friends",
    },
  },
  ecosystem: {
    heading: "Supported PC Launchers & Architecture",
    cards: {
      steam: { category: "Guide · Steam", title: "VDF detection, global achievements & live friends" },
      riot: { category: "Guide · Riot Games", title: "VALORANT, LoL, TFT, LoR & 2XKO" },
      "battlenet-epic": { category: "Guide · Battle.net & Epic", title: "Overwatch 2, CoD, Diablo IV & Epic" },
      "multi-store": { category: "Guide · Multi-Launchers", title: "Ubisoft, EA, GOG, Xbox & local .exe" },
      "tauri-rust": { category: "Architecture · Rust", title: "Tauri v2 + Rust · Native & ultra-light" },
    },
    viewAll: "View all articles",
  },
  faq: {
    heading: "Questions about Kuro",
    intro: "Everything people ask before switching to an all-in-one game launcher.",
    items: HOME_FAQ,
  },
  pillars: {
    heading: "Your complete local gaming workspace.",
    text: "Built natively for Windows, macOS & Linux with Tauri v2 (Rust), React, and Framer Motion: custom frameless window, animated loading splash, inertial smooth scrolling, and 4 obsidian palettes with frosted-glass HD artwork slideshows.",
    items: [
      "Centralize every PC game launcher in seconds.",
      "Boost FPS automatically and capture highlights without thinking.",
      "Explore your stats, monthly Wrapped, and live friends.",
    ],
  },
  cta: { badge: "100% Local · Windows, macOS & Linux", heading: "Ready to use Kuro?" },
  footer: {
    palette: "Kuro accent palette",
    product: "Product",
    productLinks: "Product links",
    library: "Unified Library",
    allArticles: "All articles",
    blogLinks: "Blog links",
    replay: "GPU Instant Replay",
    wrapped: "Monthly Wrapped",
    allGames: "All games in one launcher",
    guides: "How-to guides",
    community: "Community",
    communityLinks: "Community links",
    joinDiscord: "Join Discord",
    kofi: "Support Kuro on Ko-fi",
    github: "GitHub Repository",
    release: "Latest Release",
    languages: "Languages",
    privacy: "Privacy",
  },
  modal: {
    title: "Download Kuro",
    subtitle: "Windows, macOS & Linux · Tauri v2 (Rust)",
    close: "Close download modal",
    phoneBefore: "Kuro is a desktop app for Windows, macOS and Linux. Open",
    phoneAfter: "on your computer to install it.",
    installer: ".EXE Installer",
    windows: "Kuro for Windows (.exe)",
    mac: "Kuro for macOS (.dmg)",
    linux: "Kuro for Linux",
    ramTitle: "Idle memory footprint",
    ramNote: "~10x lighter than Electron",
    ramOthers: "Typical Electron launchers",
    footer: "100% local · Open on GitHub",
  },
  help: {
    close: "Close",
    windows: {
      title: "Your Windows download has started",
      steps: [
        "Open Kuro-Windows-Setup.exe from your downloads.",
        "If Windows shows “Windows protected your PC”, click More info, then Run anyway. Kuro’s source code is public on GitHub, but the installer isn’t code-signed yet.",
        "Kuro finds your Steam, Epic, Xbox, Battle.net and Riot games on its own.",
      ],
    },
    macos: {
      title: "Your macOS download has started",
      steps: [
        "Open Kuro-macOS.dmg and drag Kuro into Applications.",
        "If macOS says Kuro can't be opened, go to System Settings → Privacy & Security and click Open Anyway.",
        "Launch Kuro: it picks up Steam, Epic and Prism Launcher games.",
      ],
    },
    linux: {
      title: "Your Linux download has started",
      steps: [
        "Make the AppImage executable: chmod +x Kuro-Linux.AppImage",
        "Run it. It updates itself silently afterwards.",
        "Prefer a package? .deb and .rpm builds are on the GitHub release page.",
      ],
    },
  },
  consent: {
    title: "Help us improve this site?",
    text: "If you accept, Microsoft Clarity records your visit (pages, clicks, scrolling) and sets cookies. The site works the same if you refuse.",
    refuse: "Refuse",
    accept: "Accept",
    change: "Visit recording",
  },
  lightboxClose: "Close preview",
};
