// Stats are kept for 13 months. Older events go, and so does an install 13 months
// after Kuro was last used. The privacy policy (website/src/privacy/) promises this.
//
// The all-time counters stay right: what is deleted is first added to `totals`,
// which holds plain counts only.

export const KEEP_DAYS = 395;

export async function deleteOldStats(db, now = Date.now()) {
  const cutoff = new Date(now - KEEP_DAYS * 86400000).toISOString().slice(0, 10);
  const add = (name, query) =>
    db
      .prepare(
        `INSERT INTO totals (name, value) SELECT '${name}', n FROM (${query}) WHERE n > 0
         ON CONFLICT(name) DO UPDATE SET value = value + excluded.value`
      )
      .bind(cutoff);
  // One transaction: rows are never counted without being deleted, nor the reverse
  await db.batch([
    add("installs", "SELECT COUNT(*) AS n FROM installs WHERE last_day < ?1"),
    add("launches", "SELECT COUNT(*) AS n FROM events WHERE day < ?1 AND type = 'launch'"),
    add("minutes", "SELECT COALESCE(SUM(value), 0) AS n FROM events WHERE day < ?1 AND type = 'session'"),
    add("clips_auto", "SELECT COUNT(*) AS n FROM events WHERE day < ?1 AND type = 'clip' AND source = 'auto'"),
    add("clips_manual", "SELECT COUNT(*) AS n FROM events WHERE day < ?1 AND type = 'clip' AND source = 'manual'"),
    db.prepare("DELETE FROM events WHERE day < ?1").bind(cutoff),
    db.prepare("DELETE FROM installs WHERE last_day < ?1").bind(cutoff),
  ]);
}

/** SQL adding the deleted rows back to an all-time count. */
export const plusDeleted = (name) => `COALESCE((SELECT value FROM totals WHERE name = '${name}'), 0)`;
