// Kuro usage stats: Cloudflare Worker + D1.
//
// POST /v1/events   Kuro sends anonymous events (random install id, version,
//                   OS, update channel; game launches, play time, clips).
//                   The IP is never stored, only the country Cloudflare sees.
// GET  /v1/public   Public counters for the website (totals only, no game or country).
// GET  /v1/times    How long a game takes to finish (see times.js).
// GET  /dashboard?key=…   Private dashboard (key = STATS_KEY secret).
// GET  /api/summary?key=… Same numbers as JSON.

import { deleteOldStats, plusDeleted } from "./retention.js";
import { gameTimes } from "./times.js";

const TYPES = new Set(["start", "active", "launch", "session", "clip"]);
const INSTALL_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

const clip = (v, n) => (typeof v === "string" ? v.slice(0, n) : null);
const today = () => new Date().toISOString().slice(0, 10);
const daysAgo = (n) => new Date(Date.now() - n * 86400000).toISOString().slice(0, 10);

export default {
  async fetch(req, env, ctx) {
    const url = new URL(req.url);
    try {
      if (req.method === "POST" && url.pathname === "/v1/events") return await ingest(req, env);
      if (url.pathname === "/v1/public") return await publicStats(url, env, ctx);
      if (url.pathname === "/v1/times") return await gameTimes(url, env);
      if (url.pathname === "/dashboard") return await dashboard(url, env);
      if (url.pathname === "/api/summary") {
        if (!authorized(url, env)) return new Response("Unauthorized", { status: 401 });
        return Response.json(await summary(env));
      }
      return new Response("Kuro stats", { headers: { "content-type": "text/plain" } });
    } catch (e) {
      return new Response("Error", { status: 500 });
    }
  },
  async scheduled(_event, env) {
    await deleteOldStats(env.DB);
  },
};

async function ingest(req, env) {
  const text = await req.text();
  if (text.length > 16384) return new Response("Too large", { status: 413 });
  let body;
  try {
    body = JSON.parse(text);
  } catch {
    return new Response("Bad JSON", { status: 400 });
  }
  const install = String(body.install || "").toLowerCase();
  if (!INSTALL_RE.test(install)) return new Response("Bad install", { status: 400 });
  const version = clip(body.version, 32);
  const os = clip(body.os, 16);
  const channel = clip(body.channel, 16);
  const country = clip(req.cf && req.cf.country, 4);
  const day = today();
  const ts = Date.now();
  const events = (Array.isArray(body.events) ? body.events : []).slice(0, 25).filter((e) => e && TYPES.has(e.type));
  const stmts = [
    env.DB.prepare(
      `INSERT INTO installs (install, first_day, last_day, version, os, channel, country) VALUES (?1, ?2, ?2, ?3, ?4, ?5, ?6)
       ON CONFLICT(install) DO UPDATE SET last_day = excluded.last_day, version = excluded.version, os = excluded.os, channel = excluded.channel, country = excluded.country`
    ).bind(install, day, version, os, channel, country),
  ];
  for (const e of events) {
    const value = Number.isFinite(e.value) ? Math.max(0, Math.min(1e6, Math.round(e.value))) : null;
    stmts.push(
      env.DB.prepare(
        "INSERT INTO events (ts, day, install, type, version, os, channel, country, source, game, value) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)"
      ).bind(ts, day, install, e.type, version, os, channel, country, clip(e.source, 32), clip(e.game, 80), value)
    );
  }
  await env.DB.batch(stmts);
  return new Response(null, { status: 204 });
}

function authorized(url, env) {
  return Boolean(env.STATS_KEY) && url.searchParams.get("key") === env.STATS_KEY;
}

async function one(env, sql, ...args) {
  const r = await env.DB.prepare(sql).bind(...args).first();
  return r ? Object.values(r)[0] ?? 0 : 0;
}

async function all(env, sql, ...args) {
  const r = await env.DB.prepare(sql).bind(...args).all();
  return r.results || [];
}

async function summary(env) {
  const d0 = today();
  const d7 = daysAgo(6);
  const d30 = daysAgo(29);
  const [
    users, newToday, new7, dau, wau, mau, launchesToday, launches7, launchesAll, minutesAll, minutes7, clipsAuto, clipsManual,
  ] = await Promise.all([
    one(env, `SELECT COUNT(*) + ${plusDeleted("installs")} FROM installs`),
    one(env, "SELECT COUNT(*) FROM installs WHERE first_day = ?1", d0),
    one(env, "SELECT COUNT(*) FROM installs WHERE first_day >= ?1", d7),
    one(env, "SELECT COUNT(*) FROM installs WHERE last_day = ?1", d0),
    one(env, "SELECT COUNT(*) FROM installs WHERE last_day >= ?1", d7),
    one(env, "SELECT COUNT(*) FROM installs WHERE last_day >= ?1", d30),
    one(env, "SELECT COUNT(*) FROM events WHERE type = 'launch' AND day = ?1", d0),
    one(env, "SELECT COUNT(*) FROM events WHERE type = 'launch' AND day >= ?1", d7),
    one(env, `SELECT COUNT(*) + ${plusDeleted("launches")} FROM events WHERE type = 'launch'`),
    one(env, `SELECT COALESCE(SUM(value), 0) + ${plusDeleted("minutes")} FROM events WHERE type = 'session'`),
    one(env, "SELECT COALESCE(SUM(value), 0) FROM events WHERE type = 'session' AND day >= ?1", d7),
    one(env, `SELECT COUNT(*) + ${plusDeleted("clips_auto")} FROM events WHERE type = 'clip' AND source = 'auto'`),
    one(env, `SELECT COUNT(*) + ${plusDeleted("clips_manual")} FROM events WHERE type = 'clip' AND source = 'manual'`),
  ]);
  const [daily, topGames, topSources, byOs, byVersion, byChannel, byCountry, clipGames] = await Promise.all([
    all(
      env,
      `SELECT day, COUNT(DISTINCT install) AS active, SUM(type = 'launch') AS launches, SUM(CASE WHEN type = 'session' THEN value ELSE 0 END) AS minutes
       FROM events WHERE day >= ?1 GROUP BY day ORDER BY day`,
      d30
    ),
    all(env, "SELECT game, COUNT(*) AS launches, COUNT(DISTINCT install) AS players FROM events WHERE type = 'launch' AND day >= ?1 AND game IS NOT NULL GROUP BY game ORDER BY launches DESC LIMIT 25", d30),
    all(env, "SELECT source, COUNT(*) AS launches, COUNT(DISTINCT install) AS players FROM events WHERE type = 'launch' AND day >= ?1 AND source IS NOT NULL GROUP BY source ORDER BY launches DESC", d30),
    all(env, "SELECT os AS k, COUNT(*) AS n FROM installs WHERE last_day >= ?1 GROUP BY os ORDER BY n DESC", d30),
    all(env, "SELECT version AS k, COUNT(*) AS n FROM installs WHERE last_day >= ?1 GROUP BY version ORDER BY n DESC LIMIT 12", d30),
    all(env, "SELECT channel AS k, COUNT(*) AS n FROM installs WHERE last_day >= ?1 GROUP BY channel ORDER BY n DESC", d30),
    all(env, "SELECT country AS k, COUNT(*) AS n FROM installs WHERE last_day >= ?1 GROUP BY country ORDER BY n DESC LIMIT 20", d30),
    all(env, "SELECT game AS k, COUNT(*) AS n FROM events WHERE type = 'clip' AND day >= ?1 AND game IS NOT NULL GROUP BY game ORDER BY n DESC LIMIT 10", d30),
  ]);
  const newDaily = await all(env, "SELECT first_day AS day, COUNT(*) AS n FROM installs WHERE first_day >= ?1 GROUP BY first_day", d30);
  return {
    generated_at: new Date().toISOString(),
    users, new_today: newToday, new_7d: new7, dau, wau, mau,
    launches: { today: launchesToday, d7: launches7, all: launchesAll },
    play_hours: { all: Math.round(minutesAll / 60), d7: Math.round(minutes7 / 60) },
    clips: { auto: clipsAuto, manual: clipsManual },
    daily: daily.map((d) => ({ ...d, new: (newDaily.find((n) => n.day === d.day) || { n: 0 }).n })),
    top_games: topGames, top_sources: topSources, clip_games: clipGames,
    by_os: byOs, by_version: byVersion, by_channel: byChannel, by_country: byCountry,
  };
}

// Installers only: latest.json and .app.tar.gz are fetched by the updater.
const INSTALLER_RE = /\.(exe|msi|dmg|AppImage|deb|rpm)$/;

/** Installer downloads over every GitHub release, kept one hour. Null when GitHub is unreachable. */
async function downloadCount(ctx) {
  const key = new Request("https://stats.kurolauncher.xyz/cache/downloads");
  const hit = await caches.default.match(key);
  if (hit) return (await hit.json()).downloads;
  try {
    const res = await fetch("https://api.github.com/repos/Kurolauncher/kuro-launcher/releases?per_page=100", {
      headers: { accept: "application/vnd.github+json", "user-agent": "kuro-stats" },
      signal: AbortSignal.timeout(4000),
    });
    if (!res.ok) return null;
    let downloads = 0;
    for (const release of await res.json())
      for (const asset of release.assets) if (INSTALLER_RE.test(asset.name)) downloads += asset.download_count;
    ctx.waitUntil(caches.default.put(key, Response.json({ downloads }, { headers: { "cache-control": "public, max-age=3600" } })));
    return downloads;
  } catch {
    return null;
  }
}

/**
 * Installs in a game right now: a launch in the last 4 hours with no session
 * end since. An estimate, because Kuro sends no heartbeat while a game runs.
 */
const PLAYING_SQL = `SELECT COUNT(*) FROM (
  SELECT MAX(CASE WHEN type = 'launch' THEN ts END) AS launched, MAX(CASE WHEN type = 'session' THEN ts END) AS ended
  FROM events WHERE day >= ?1 AND type IN ('launch', 'session') GROUP BY install
) WHERE launched >= ?2 AND (ended IS NULL OR ended < launched)`;

async function publicStats(url, env, ctx) {
  // Every visitor of the website polls this: D1 is read once a minute per Cloudflare location
  const key = new Request(`${url.origin}/v1/public`);
  const hit = await caches.default.match(key);
  if (hit) return hit;
  const [users, activeToday, activeWeek, launches, minutes, playing, downloads] = await Promise.all([
    one(env, `SELECT COUNT(*) + ${plusDeleted("installs")} FROM installs`),
    one(env, "SELECT COUNT(*) FROM installs WHERE last_day = ?1", today()),
    one(env, "SELECT COUNT(*) FROM installs WHERE last_day >= ?1", daysAgo(6)),
    one(env, `SELECT COUNT(*) + ${plusDeleted("launches")} FROM events WHERE type = 'launch'`),
    one(env, `SELECT COALESCE(SUM(value), 0) + ${plusDeleted("minutes")} FROM events WHERE type = 'session'`),
    one(env, PLAYING_SQL, daysAgo(1), Date.now() - 4 * 3600000),
    downloadCount(ctx),
  ]);
  const res = Response.json(
    {
      players: users,
      games_launched: launches,
      playing_now: playing,
      active_today: activeToday,
      active_week: activeWeek,
      hours_played: Math.round(minutes / 60),
      downloads,
    },
    { headers: { "cache-control": "public, max-age=60", "access-control-allow-origin": "*" } }
  );
  ctx.waitUntil(caches.default.put(key, res.clone()));
  return res;
}

const esc = (s) => String(s ?? "—").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const fmt = (n) => Number(n || 0).toLocaleString("en-US");

function table(title, rows, cols) {
  const max = Math.max(1, ...rows.map((r) => Number(r[cols[1][0]]) || 0));
  return `<section><h2>${esc(title)}</h2><table>${rows
    .map(
      (r) => `<tr><td>${esc(r[cols[0][0]] || "unknown")}</td>${cols
        .slice(1)
        .map(([k], i) => `<td class="num">${i === 0 ? `<span class="bar" style="width:${Math.round(((Number(r[k]) || 0) / max) * 120)}px"></span>` : ""}${fmt(r[k])}</td>`)
        .join("")}</tr>`
    )
    .join("") || `<tr><td class="muted">No data yet</td></tr>`}</table></section>`;
}

function chart(daily) {
  const w = 900, h = 220, pad = 30;
  const max = Math.max(1, ...daily.map((d) => d.active), ...daily.map((d) => d.launches));
  const x = (i) => pad + (i * (w - pad * 2)) / Math.max(1, daily.length - 1);
  const y = (v) => h - pad - (v / max) * (h - pad * 2);
  const line = (k) => daily.map((d, i) => `${i ? "L" : "M"}${x(i).toFixed(1)},${y(d[k]).toFixed(1)}`).join(" ");
  const bars = daily.map((d, i) => `<rect x="${(x(i) - 4).toFixed(1)}" y="${y(d.new).toFixed(1)}" width="8" height="${(h - pad - y(d.new)).toFixed(1)}" rx="2" fill="#3b82f6" opacity="0.7"><title>${d.day}: ${d.new} new</title></rect>`).join("");
  const labels = daily.filter((_, i) => i % 5 === 0 || i === daily.length - 1).map((d) => `<text x="${x(daily.indexOf(d)).toFixed(1)}" y="${h - 8}" text-anchor="middle">${d.day.slice(5)}</text>`).join("");
  return `<svg viewBox="0 0 ${w} ${h}" class="chart">${bars}<path d="${line("active")}" fill="none" stroke="#f5b301" stroke-width="3"/><path d="${line("launches")}" fill="none" stroke="#22c55e" stroke-width="2" stroke-dasharray="6 5"/>${labels}</svg>
  <div class="legend"><span style="color:#f5b301">━ active players</span><span style="color:#22c55e">┅ games launched</span><span style="color:#3b82f6">▮ new installs</span></div>`;
}

async function dashboard(url, env) {
  if (!authorized(url, env)) return new Response("Unauthorized", { status: 401 });
  const s = await summary(env);
  const card = (label, value, sub = "") => `<div class="card"><div class="label">${label}</div><div class="value">${value}</div><div class="sub">${sub}</div></div>`;
  const html = `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>Kuro stats</title>
<style>
:root{color-scheme:dark}body{margin:0;background:#09090b;color:#f4f4f5;font:15px/1.5 system-ui,Segoe UI,Inter,sans-serif}
main{max-width:1100px;margin:0 auto;padding:32px 20px 60px}h1{font-size:28px;margin:0 0 4px}h2{font-size:15px;color:#a1a1aa;text-transform:uppercase;letter-spacing:.08em;margin:0 0 10px}
.muted,.sub{color:#71717a;font-size:13px}.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(180px,1fr));gap:12px;margin:24px 0}
.card{background:#18181b;border:1px solid #27272a;border-radius:16px;padding:16px}.label{color:#a1a1aa;font-size:13px}.value{font-size:30px;font-weight:800;margin-top:4px}
section{background:#18181b;border:1px solid #27272a;border-radius:16px;padding:16px;margin-top:14px}.cols{display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:14px}
table{width:100%;border-collapse:collapse}td{padding:6px 4px;border-top:1px solid #27272a}tr:first-child td{border-top:0}.num{text-align:right;white-space:nowrap}
.bar{display:inline-block;height:8px;border-radius:4px;background:#f5b301;margin-right:8px;vertical-align:middle;opacity:.8}.chart{width:100%;height:auto}.chart text{fill:#71717a;font-size:11px}
.legend{display:flex;gap:18px;font-size:13px;margin-top:6px}
</style></head><body><main>
<h1>Kuro stats</h1><div class="muted">Updated ${esc(s.generated_at.replace("T", " ").slice(0, 16))} UTC · anonymous usage data from Kuro</div>
<div class="grid">
${card("Total installs", fmt(s.users), `+${fmt(s.new_today)} today · +${fmt(s.new_7d)} this week`)}
${card("Active today", fmt(s.dau), "daily players")}
${card("Active this week", fmt(s.wau), "weekly players")}
${card("Active this month", fmt(s.mau), "monthly players")}
${card("Games launched", fmt(s.launches.all), `${fmt(s.launches.today)} today · ${fmt(s.launches.d7)} this week`)}
${card("Play time", `${fmt(s.play_hours.all)} h`, `${fmt(s.play_hours.d7)} h this week`)}
${card("Clips saved", fmt(s.clips.auto + s.clips.manual), `${fmt(s.clips.auto)} auto · ${fmt(s.clips.manual)} manual`)}
</div>
<section><h2>Last 30 days</h2>${chart(s.daily)}</section>
<div class="cols">
${table("Top games (30 days)", s.top_games, [["game"], ["launches"], ["players"]])}
${table("Launchers used (30 days)", s.top_sources, [["source"], ["launches"], ["players"]])}
${table("Operating systems", s.by_os, [["k"], ["n"]])}
${table("Versions", s.by_version, [["k"], ["n"]])}
${table("Update channel", s.by_channel, [["k"], ["n"]])}
${table("Countries", s.by_country, [["k"], ["n"]])}
${table("Most clipped games", s.clip_games, [["k"], ["n"]])}
</div>
</main></body></html>`;
  return new Response(html, { headers: { "content-type": "text/html; charset=utf-8", "cache-control": "no-store" } });
}
