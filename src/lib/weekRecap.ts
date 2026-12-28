import type { CaptureItem, Game, PlaytimeAnalytics } from "../types";
import { api, formatMinutesShort, resolveImageSrc } from "./tauri";

const W = 1080;
const H = 1350;
const PAD = 72;
const FONT = '"Segoe UI", system-ui, sans-serif';

export interface WeekRecap {
  minutes: number;
  previousMinutes: number;
  /** Seven days, oldest first; the last one is today. */
  days: { date: Date; minutes: number }[];
  top: { name: string; game: Game | undefined; minutes: number }[];
  gamesPlayed: number;
  clipCount: number;
  bestClips: CaptureItem[];
}

const ymd = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
const daysAgo = (now: Date, n: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() - n);

/** The last seven days, today included. */
export function buildWeekRecap(analytics: PlaytimeAnalytics, games: Game[], captures: CaptureItem[], now = new Date()): WeekRecap {
  const total = (d: Date) => analytics.daily_totals[ymd(d)] ?? 0;
  const days = [6, 5, 4, 3, 2, 1, 0].map((n) => ({ date: daysAgo(now, n), minutes: total(daysAgo(now, n)) }));
  let previousMinutes = 0;
  for (let n = 7; n < 14; n += 1) previousMinutes += total(daysAgo(now, n));

  const byId = new Map(games.map((g) => [g.id, g]));
  const played = Object.entries(analytics.game_daily_minutes)
    .map(([id, map]) => ({ game: byId.get(id), minutes: days.reduce((sum, d) => sum + (map[ymd(d.date)] ?? 0), 0) }))
    // A game removed since has no name left to show.
    .flatMap((g) => (g.game && g.minutes > 0 ? [{ ...g, name: g.game.name }] : []))
    .sort((a, b) => b.minutes - a.minutes);

  const since = days[0].date.getTime() / 1000;
  const clips = captures.filter((c) => c.kind === "clip" && c.created_at >= since);
  // The pinned ones first, then the ones Kuro took on an action.
  const rank = (c: CaptureItem) => (c.pinned ? 2 : 0) + (c.trigger_label ? 1 : 0);
  return {
    minutes: days.reduce((sum, d) => sum + d.minutes, 0),
    previousMinutes,
    days,
    top: played.slice(0, 3),
    gamesPlayed: played.length,
    clipCount: clips.length,
    bestClips: [...clips].sort((a, b) => rank(b) - rank(a) || b.created_at - a.created_at).slice(0, 3),
  };
}

/** Null when the picture is missing or can't be drawn: the image goes on without it. */
function load(src: string | undefined): Promise<HTMLImageElement | null> {
  if (!src) return Promise.resolve(null);
  return new Promise((resolve) => {
    const img = new Image();
    // Without this, a picture from another site would block saving the image.
    img.crossOrigin = "anonymous";
    img.onload = () => resolve(img);
    img.onerror = () => resolve(null);
    // Its own address: a copy cached without that permission would be refused.
    img.src = src.startsWith("http") && !src.includes("asset.localhost") ? `${src}${src.includes("?") ? "&" : "?"}recap=1` : src;
    window.setTimeout(() => resolve(null), 6000);
  });
}

function cover(ctx: CanvasRenderingContext2D, img: HTMLImageElement, x: number, y: number, w: number, h: number) {
  const scale = Math.max(w / img.width, h / img.height);
  const [sw, sh] = [w / scale, h / scale];
  ctx.drawImage(img, (img.width - sw) / 2, (img.height - sh) / 2, sw, sh, x, y, w, h);
}

function rounded(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number, img: HTMLImageElement | null, color: string) {
  ctx.save();
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
  ctx.clip();
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
  if (img) cover(ctx, img, x, y, w, h);
  ctx.restore();
}

function fit(ctx: CanvasRenderingContext2D, text: string, width: number): string {
  if (ctx.measureText(text).width <= width) return text;
  let cut = text;
  while (cut && ctx.measureText(`${cut}…`).width > width) cut = cut.slice(0, -1);
  return `${cut.trimEnd()}…`;
}

export interface RecapWords {
  title: string;
  playtime: string;
  /** Under the total, e.g. "+20% vs last week". Empty when unknown. */
  change: string;
  games: string;
  clips: string;
  bestClips: string;
}

/** The recap as a 1080 × 1350 PNG. */
export async function drawWeekRecap(recap: WeekRecap, words: RecapWords, accent: string, locale: string): Promise<Blob> {
  const canvas = document.createElement("canvas");
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("canvas");
  const [hero, covers, clips] = await Promise.all([
    load(resolveImageSrc(recap.top[0]?.game?.hero_url)),
    Promise.all(recap.top.map((t) => load(resolveImageSrc(t.game?.cover_url || t.game?.icon_url || t.game?.hero_url)))),
    Promise.all(recap.bestClips.map((c) => api.clipThumbnail(c.path).then((p) => load(resolveImageSrc(p))).catch(() => null))),
  ]);
  const text = (value: string, x: number, y: number, size: number, weight: number, color: string, width = W - PAD * 2) => {
    ctx.font = `${weight} ${size}px ${FONT}`;
    ctx.fillStyle = color;
    ctx.fillText(fit(ctx, value, width), x, y);
  };

  ctx.fillStyle = "#0a0a0c";
  ctx.fillRect(0, 0, W, H);
  if (hero) {
    ctx.globalAlpha = 0.55;
    cover(ctx, hero, 0, 0, W, 620);
    ctx.globalAlpha = 1;
  }
  const fade = ctx.createLinearGradient(0, 0, 0, 620);
  fade.addColorStop(0, "rgba(10,10,12,0.35)");
  fade.addColorStop(1, "#0a0a0c");
  ctx.fillStyle = fade;
  ctx.fillRect(0, 0, W, 621);

  const date = new Intl.DateTimeFormat(locale, { day: "numeric", month: "long" });
  text("KURO", PAD, 110, 34, 800, "#ffffff");
  text(words.title, PAD, 200, 60, 800, "#ffffff");
  text(`${date.format(recap.days[0].date)} – ${date.format(recap.days[6].date)}`, PAD, 248, 30, 500, "rgba(255,255,255,0.7)");

  text(formatMinutesShort(recap.minutes), PAD, 400, 120, 800, "#ffffff");
  text([words.playtime, words.change].filter(Boolean).join(" · "), PAD, 452, 30, 500, "rgba(255,255,255,0.7)");
  text([words.games, words.clips].filter(Boolean).join(" · "), PAD, 496, 30, 500, "rgba(255,255,255,0.7)");

  // One bar per day.
  const most = Math.max(1, ...recap.days.map((d) => d.minutes));
  const slot = (W - PAD * 2) / 7;
  const weekday = new Intl.DateTimeFormat(locale, { weekday: "short" });
  ctx.textAlign = "center";
  recap.days.forEach((d, i) => {
    const x = PAD + i * slot + 14;
    const h = Math.max(8, (d.minutes / most) * 130);
    ctx.fillStyle = d.minutes > 0 ? accent : "rgba(255,255,255,0.14)";
    ctx.beginPath();
    ctx.roundRect(x, 690 - h, slot - 28, h, Math.min(14, h / 2));
    ctx.fill();
    text(weekday.format(d.date), x + (slot - 28) / 2, 728, 24, 500, "rgba(255,255,255,0.6)", slot);
  });
  ctx.textAlign = "left";

  recap.top.forEach((t, i) => {
    const y = 776 + i * 112;
    rounded(ctx, PAD, y, 72, 96, 14, covers[i], "rgba(255,255,255,0.1)");
    text(t.name, PAD + 100, y + 44, 36, 700, "#ffffff", W - PAD * 2 - 100);
    text(formatMinutesShort(t.minutes), PAD + 100, y + 82, 28, 500, "rgba(255,255,255,0.65)");
  });

  const shots = clips.filter((c) => c !== null);
  if (shots.length > 0) {
    text(words.bestClips, PAD, 1150, 28, 600, "rgba(255,255,255,0.75)");
    const w = (W - PAD * 2 - 2 * 20) / 3;
    shots.forEach((img, i) => rounded(ctx, PAD + i * (w + 20), 1170, w, w * 0.4, 16, img, "#18181b"));
  }

  return new Promise((resolve, reject) => canvas.toBlob((b) => (b ? resolve(b) : reject(new Error("png"))), "image/png"));
}
