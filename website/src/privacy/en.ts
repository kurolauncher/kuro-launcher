import type { PrivacyText } from ".";

// Keep in step with src-tauri/src/telemetry.rs, stats-worker/ and src/data/analytics.ts (Clarity), in every language.
export const privacy: PrivacyText = {
  seoTitle: "Privacy Policy | Kuro Launcher",
  seoDescription:
    "What Kuro Launcher and kurolauncher.xyz collect, why, who receives it, and how to turn it off: usage stats, Microsoft Clarity, clip sharing and your rights.",
  title: "Privacy policy",
  updated: "Last updated: December 31, 2026",
  markdown: `Kuro needs no account. Your library, clips and settings stay on your PC unless you choose to share something. The app sends a few usage stats only if you agree, and this website measures its visits.

This page covers the Kuro app and kurolauncher.xyz. Both are run by the Kuro Launcher team, who you can reach on [Discord](https://discord.gg/mnvFkqQ7j).

## Usage stats sent by the app

Nothing is sent until you say yes. Kuro asks once, when it first starts or after an update from an older version. Before version 2.1, these stats were sent unless you turned them off.

They tell us how many people use Kuro, which versions, and what to improve. Each message contains:

- a random ID created for your installation, not linked to a name, an email or a game account
- the Kuro version, your system (Windows, macOS or Linux) and your update channel
- when Kuro starts, and once a day while it keeps running
- the games you launch from Kuro, by title, and the launcher they come from
- the title of each game Kuro sees running, even if you started it elsewhere, and how many minutes you played. Games you hide from your Discord status are left out.
- when a clip is saved, whether it was automatic, and for which game. The clip itself is never sent.

Our server adds the date, the time and your country. Your country is worked out from your IP address, which we do not store.

When you open a game's page, Kuro also asks our server how long the game takes to finish. This starts once you have answered the question above, even if you said no to the stats. That request contains the game's title or Steam number, without your installation ID. Our server gets the answer from IGDB, which receives nothing about you.

**To change your mind:** Settings → Advanced. "Share usage stats" turns the stats on or off, and "Time to finish a game" has its own switch.

The totals shown on this site, such as active players and games launched, come from these stats. They never show an individual player.

## What stays on your PC

Your library, play history, clips, screenshots and settings are stored on your computer. Voice commands use Windows speech recognition offline, so your voice is not sent to us.

## Services the app contacts

Kuro connects directly to other services to do its job. Like any website you visit, they see your IP address and apply their own privacy policies.

- **Game stores and publishers**, such as Steam, Epic Games, Riot Games and Roblox, for covers, news, prices, achievements and stats. If you add a Steam key, it is used with Steam only.
- **Riot Games, for VALORANT clips**, only if you turn this option on. It is off by default. After a match, Kuro then uses your Riot session to read the match history and correct your clips. Your session is sent only to Riot, never to us. Riot has not approved this use, so there may be a risk for your account.
- **Other game databases**, such as ProtonDB, SteamGridDB and CheapShark, for compatibility, artwork and deals.
- **GitHub**, to download Kuro and its updates.
- **Discord**, to show the game you are playing on your profile. You can turn this off in Kuro's settings.

## When you share a clip

A clip leaves your PC only when you press the share or Discord button.

- **Share link:** the file goes to Litterbox, which keeps it for up to 72 hours. If Litterbox does not respond, it goes to Uguu, for about 3 hours. Anyone with the link can watch the clip.
- **Streamable:** if you added your Streamable account, clips go there instead and stay until you delete them. Your password is stored on your PC, and encrypted on Windows.
- **Discord:** the file goes to the channel you set up.

## This website

We use **Microsoft Clarity** to see how the site is used and fix what doesn't work. It records the pages you view, your clicks, scrolling and mouse movements, your type of device and browser, and your country. We can replay a visit from this. The site has no form and never asks for your name or email.

Microsoft says Clarity keeps recordings for 30 days, and heatmaps and some recordings for up to 9 months. It uses cookies to recognize a returning visitor.

- **In the European Economic Area, the United Kingdom and Switzerland**, Clarity loads only if you accept it. Your country comes from Cloudflare, and we don't store it.
- **In other countries**, Clarity loads with the page.

We keep your answer in your browser for six months. You can change it at any time with "Visit recording" at the bottom of every page: if you refuse, Clarity stops and its cookies are deleted.

If Global Privacy Control is on in your browser, we don't load Clarity unless you accept it yourself. The site works the same without it. See also the [Microsoft privacy statement](https://www.microsoft.com/privacy/privacystatement).

The site and our stats server are hosted by **Cloudflare**, which processes IP addresses to deliver pages and block attacks. Downloads come from **GitHub**.

## Why we may use this data, and for how long

The app's usage stats, and Clarity where we ask for it, rely on your consent, which you can withdraw at any time. For the rest, we rely on our legitimate interest in understanding how Kuro and its site are used, and in improving them. We don't sell this data, and we show no ads.

We delete each usage stat after 13 months, and your installation's record 13 months after you last used Kuro. After that, we keep only overall totals, such as the number of games launched. You can ask us to delete yours at any time.

Microsoft, Cloudflare and GitHub may process data outside your country, including in the United States.

## Your rights

Depending on where you live, you can ask to see, correct or delete your data, or object to its use. In the European Union, you can also complain to your data protection authority.

Because the stats carry no name, we need your installation ID to find yours. On Windows, it is the \`install_id\` value in this file:

\`%APPDATA%\\com.personal.steamlauncher\\launcher_data.json\`

Send it to a member of the team in a private message on [Discord](https://discord.gg/mnvFkqQ7j), not in a public channel. Send only that value: the file also contains your other settings.

## Changes

If what we collect changes, we will update this page and its date. Kuro's [source code is public](https://github.com/Kurolauncher/kuro-launcher), so you can check what the app sends.`,
};
