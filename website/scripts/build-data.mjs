// Writes src/data/build-data.json before every build: the latest stable version
// (structured data) and a snapshot of the public counters, so the prerendered
// page already shows real numbers. Never fails a build: falls back when offline.
import fs from "fs";
import path from "path";
import { fileURLToPath } from "url";

const out = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../src/data/build-data.json");

const FALLBACK = {
  version: "2.0.1",
  stats: { playing_now: 0, active_today: 0, active_week: 47, games_launched: 318, hours_played: 302, downloads: 3193 },
};

async function getJson(url) {
  try {
    const res = await fetch(url, { headers: { "user-agent": "kuro-website-build" }, signal: AbortSignal.timeout(8000) });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return await res.json();
  } catch (e) {
    console.warn(`build-data: ${url} unavailable (${e.message}), using the fallback`);
    return null;
  }
}

const [releases, live] = await Promise.all([
  getJson("https://api.github.com/repos/Kurolauncher/kuro-launcher/releases?per_page=100"),
  getJson("https://stats.kurolauncher.xyz/v1/public"),
]);

const stats = { ...FALLBACK.stats };
for (const key of Object.keys(stats)) if (Number.isFinite(live?.[key])) stats[key] = live[key];

// GitHub often rate-limits the stats Worker's shared address, so count the downloads here too.
// Installers only: latest.json and .app.tar.gz are fetched by the updater.
if (releases) {
  const downloads = releases
    .flatMap((r) => r.assets)
    .filter((a) => /\.(exe|msi|dmg|AppImage|deb|rpm)$/.test(a.name))
    .reduce((sum, a) => sum + a.download_count, 0);
  stats.downloads = Math.max(downloads, stats.downloads);
}
const latest = releases?.find((r) => !r.prerelease && !r.draft);
const version = /^v?(\d+\.\d+\.\d+)$/.exec(latest?.tag_name ?? "")?.[1] ?? FALLBACK.version;

fs.writeFileSync(out, `${JSON.stringify({ version, stats }, null, 2)}\n`);
console.log(`build-data: v${version}, ${JSON.stringify(stats)}`);
