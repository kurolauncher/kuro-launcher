// GET /v1/times?steam=<appid>  or  ?name=<title>
// How long a game takes to finish, from IGDB (https://api-docs.igdb.com, Game
// Time To Beat). IGDB wants a secret, so Kuro asks this worker instead.
//
// Secrets: a Twitch application (https://dev.twitch.tv/console/apps, client
// type "Confidential"), then in this folder:
//   npx wrangler@3 secret put IGDB_CLIENT_ID
//   npx wrangler@3 secret put IGDB_CLIENT_SECRET
// Without them the endpoint answers 503 and Kuro shows no times.
//
// Nothing about who asks is stored. Answers are cached for a week: IGDB allows
// 4 requests per second for everyone together.

const WEEK = 7 * 86400;
const STEAM = 1; // IGDB's external_game_source

let token = { value: "", until: 0 };

async function accessToken(env, fetcher) {
  if (token.value && Date.now() < token.until) return token.value;
  const q = new URLSearchParams({
    client_id: env.IGDB_CLIENT_ID,
    client_secret: env.IGDB_CLIENT_SECRET,
    grant_type: "client_credentials",
  });
  const res = await fetcher(`https://id.twitch.tv/oauth2/token?${q}`, { method: "POST" });
  if (!res.ok) throw new Error(`token ${res.status}`);
  const body = await res.json();
  token = { value: body.access_token, until: Date.now() + (body.expires_in - 3600) * 1000 };
  return token.value;
}

async function igdb(env, fetcher, endpoint, query) {
  const res = await fetcher(`https://api.igdb.com/v4/${endpoint}`, {
    method: "POST",
    headers: {
      "Client-ID": env.IGDB_CLIENT_ID,
      Authorization: `Bearer ${await accessToken(env, fetcher)}`,
      Accept: "application/json",
    },
    body: query,
  });
  if (res.status === 401) token = { value: "", until: 0 };
  if (!res.ok) throw new Error(`${endpoint} ${res.status}`);
  return res.json();
}

/** "The Witcher® 3: Wild Hunt" and "the witcher 3 wild hunt" are the same title. */
export const titleKey = (s) =>
  s.replace(/[™®©]/g, "").normalize("NFKD").toLowerCase().replace(/[\u0300-\u036f]/g, "").replace(/[^\p{L}\p{N}]+/gu, " ").trim();

async function findGame(env, fetcher, steam, name) {
  if (steam) {
    const [hit] = await igdb(env, fetcher, "external_games", `fields game; where uid = "${steam}" & external_game_source = ${STEAM}; limit 1;`);
    return hit ? hit.game : null;
  }
  const found = await igdb(env, fetcher, "games", `search "${name.replace(/["\\;]/g, " ")}"; fields name; limit 10;`);
  // Only the same title: a wrong game's times are worse than none.
  const hit = found.find((g) => titleKey(g.name) === titleKey(name));
  return hit ? hit.id : null;
}

/** Seconds as whole minutes, null when IGDB has no value. */
const minutes = (s) => (Number.isFinite(s) && s > 0 ? Math.round(s / 60) : null);

export async function lookup(env, steam, name, fetcher = fetch) {
  const id = await findGame(env, fetcher, steam, name);
  const [t] = id ? await igdb(env, fetcher, "game_time_to_beats", `fields hastily,normally,completely,count; where game_id = ${id}; limit 1;`) : [];
  return {
    story: minutes(t && t.hastily),
    extras: minutes(t && t.normally),
    complete: minutes(t && t.completely),
    count: (t && t.count) || 0,
  };
}

export async function gameTimes(url, env) {
  const steam = (url.searchParams.get("steam") || "").trim();
  const name = (url.searchParams.get("name") || "").trim();
  if (steam ? !/^\d{1,10}$/.test(steam) : !name || name.length > 120) return new Response("Bad request", { status: 400 });
  if (!env.IGDB_CLIENT_ID || !env.IGDB_CLIENT_SECRET) {
    return new Response("Not set up", { status: 503, headers: { "cache-control": "no-store" } });
  }
  const key = new Request(`${url.origin}/v1/times?${new URLSearchParams(steam ? { steam } : { name: titleKey(name) })}`);
  const cached = await caches.default.match(key);
  if (cached) return cached;
  const res = Response.json(await lookup(env, steam, name), {
    headers: { "cache-control": `public, max-age=${WEEK}` },
  });
  await caches.default.put(key, res.clone());
  return res;
}
