-- 0001_init.sql — portable between SQLite and PostgreSQL (TEXT ids, TEXT timestamps)

CREATE TABLE IF NOT EXISTS users (
  id            TEXT PRIMARY KEY,
  email         TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,
  display_name  TEXT NOT NULL,
  role          TEXT NOT NULL DEFAULT 'member',
  created_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sessions (
  token      TEXT PRIMARY KEY,
  user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_sessions_expires ON sessions(expires_at);

CREATE TABLE IF NOT EXISTS social_posts (
  id           TEXT PRIMARY KEY,
  url          TEXT NOT NULL,
  platform     TEXT NOT NULL,
  title        TEXT,
  muscle_slug  TEXT NOT NULL,
  tab          TEXT NOT NULL,
  category     TEXT NOT NULL,
  note         TEXT,
  lang         TEXT,
  submitted_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  status       TEXT NOT NULL DEFAULT 'pending',
  created_at   TEXT NOT NULL,
  reviewed_by  TEXT REFERENCES users(id) ON DELETE SET NULL,
  reviewed_at  TEXT
);

CREATE INDEX IF NOT EXISTS idx_posts_lookup ON social_posts(muscle_slug, status, tab);

CREATE TABLE IF NOT EXISTS comments (
  id          TEXT PRIMARY KEY,
  muscle_slug TEXT NOT NULL,
  user_id     TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  body        TEXT NOT NULL,
  word_count  INTEGER NOT NULL,
  created_at  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_comments_lookup ON comments(muscle_slug, created_at);

CREATE TABLE IF NOT EXISTS comment_usage (
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  day     TEXT NOT NULL,
  words   INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (user_id, day)
);
