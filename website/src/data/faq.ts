export interface FaqItem {
  question: string;
  answer: string;
}

/** Shown on the home page and mirrored in the FAQPage structured data. */
export const HOME_FAQ: FaqItem[] = [
  {
    question: "Is Kuro free?",
    answer:
      "Yes. Kuro is free to download and use. It runs locally on your PC, is distributed through GitHub releases and updates itself silently in the background.",
  },
  {
    question: "Is Kuro Launcher safe? Why does Windows show a warning?",
    answer:
      "Kuro’s full source code is public on GitHub and every installer is built from it by GitHub Actions. The Windows installer isn't code-signed yet, and Windows SmartScreen shows “Windows protected your PC” for any new unsigned app. Click More info, then Run anyway. Updates are verified with a signature before they install.",
  },
  {
    question: "Does Kuro collect data?",
    answer:
      "Kuro needs no account and your library, clips and settings stay on your PC. It sends usage stats only if you say yes when it asks: a random install ID, version, system, update channel, games launched, play time and clip counts. The server adds your country and never stores your IP address. You can change your mind in Settings → Advanced. The live counters on this site come from these stats.",
  },
  {
    question: "Which game launchers and stores does Kuro support?",
    answer:
      "Steam, Epic Games, Riot Games (VALORANT, League of Legends, TFT), Battle.net, Ubisoft Connect, EA App, GOG, Xbox / Microsoft Store, Rockstar Games Launcher, Roblox (Bloxstrap and Fishstrap too), RecompLauncher and Prism Launcher. You can also add any local .exe game by hand.",
  },
  {
    question: "Does Kuro work on Linux and macOS?",
    answer:
      "Yes. Kuro runs on Windows 10/11, macOS and Linux (AppImage, .deb and .rpm). On Linux it finds Steam games (Proton included) and games installed with Heroic or Legendary; on macOS it supports Steam, Epic Games, RecompLauncher and Prism Launcher. Clips and instant replay work on Windows, and on Linux with X11 (not Wayland); on macOS, Kuro takes screenshots only.",
  },
  {
    question: "How do Kuro's automatic clips work?",
    answer:
      "Kuro keeps the last seconds of gameplay in a GPU replay buffer. When you get a kill it waits a few seconds for the next one, then saves a single clip named after the best moment: Double, Triple, Quadra Kill or ACE. It reads the VALORANT kill feed, CS2 and Dota 2 Game State Integration and the League of Legends Live Client API, and Fortnite's own replay files once the match ends.",
  },
  {
    question: "Can Kuro replace a separate clipping or recording app?",
    answer:
      "For most players, yes. Kuro includes Medal-style auto-clips and a hardware-encoded instant replay (NVENC, AMF or Quick Sync) that keeps frames on the graphics card, so recording costs very little CPU.",
  },
  {
    question: "Does Kuro Boost really increase FPS?",
    answer:
      "Kuro Boost removes what holds a game back: it assigns the dedicated GPU before launch, switches Windows to Best performance mode when plugged in and lowers the priority of background apps. Everything is restored when you quit, or at the next start if Kuro was cut off. It never touches anti-cheat, audio or voice chat.",
  },
  {
    question: "How much RAM does Kuro use?",
    answer:
      "About 45 MB at idle. Kuro is built with Tauri v2 and Rust and uses the system WebView instead of bundling a full Chromium browser like Electron launchers do.",
  },
  {
    question: "Is Kuro an alternative to Playnite or GOG Galaxy?",
    answer:
      "Kuro plays the same role of gathering every store into one library, and adds built-in auto-clips, GPU instant replay, Kuro Boost, playtime stats with a monthly Wrapped and Discord Rich Presence.",
  },
  {
    question: "Is Kuro Launcher made by Kuro Games?",
    answer:
      "No. Kuro Launcher is an independent PC game launcher with public source code and is not affiliated with Kuro Games, the studio behind Wuthering Waves and Punishing: Gray Raven. To play their games, use the official Kuro Games launcher or Steam; games installed through Steam show up in Kuro Launcher with the rest of your library.",
  },
];
