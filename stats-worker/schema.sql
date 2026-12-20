-- Kuro usage stats (anonymous): one random id per install, no IP, no account.
CREATE TABLE IF NOT EXISTS installs (
  install TEXT PRIMARY KEY,
  first_day TEXT NOT NULL,
  last_day TEXT NOT NULL,
  version TEXT,
  os TEXT,
  channel TEXT,
  country TEXT
);
CREATE TABLE IF NOT EXISTS events (
  ts INTEGER NOT NULL,
  day TEXT NOT NULL,
  install TEXT NOT NULL,
  type TEXT NOT NULL,
  version TEXT,
  os TEXT,
  channel TEXT,
  country TEXT,
  source TEXT,
  game TEXT,
  value INTEGER
);
CREATE INDEX IF NOT EXISTS events_day ON events (day);
CREATE INDEX IF NOT EXISTS events_type_day ON events (type, day);
CREATE INDEX IF NOT EXISTS installs_last ON installs (last_day);
