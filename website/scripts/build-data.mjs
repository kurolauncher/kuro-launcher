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

const [release, live] = await Promise.all([
  getJson("https://api.github.com/repos/Kurolauncher/kuro-launcher/releases/latest"),
  getJson("https://stats.kurolauncher.xyz/v1/public"),
]);

const stats = { ...FALLBACK.stats };
for (const key of Object.keys(stats)) if (Number.isFinite(live?.[key])) stats[key] = live[key];
const version = /^v?(\d+\.\d+\.\d+)$/.exec(release?.tag_name ?? "")?.[1] ?? FALLBACK.version;

fs.writeFileSync(out, `${JSON.stringify({ version, stats }, null, 2)}\n`);
console.log(`build-data: v${version}, ${JSON.stringify(stats)}`);
