CREATE TABLE IF NOT EXISTS bookmarks (
  id           INTEGER PRIMARY KEY AUTOINCREMENT CHECK (id BETWEEN 1 AND 4294967295),
  title        TEXT NOT NULL,
  original_url TEXT NOT NULL,
  url          TEXT NOT NULL,
  created_at   INTEGER NOT NULL DEFAULT (unixepoch()),
  slugs        TEXT NOT NULL,
  options      TEXT NOT NULL,
  source       TEXT NOT NULL,
  dom          TEXT NOT NULL,
  mhtml        TEXT,
  photo        TEXT,
  width        INTEGER,
  height       INTEGER,
  markdown     TEXT,
  issue        TEXT,
  thumbnail    BLOB CHECK(length(thumbnail) <= 32768),
  text_sdr     BLOB,
  image_sdr    BLOB,
  clip_sdr     BLOB,
  CHECK((photo IS NULL AND width IS NULL AND height IS NULL)
     OR (photo IS NOT NULL AND width > 0 AND height > 0))
) STRICT;
PRAGMA user_version=1;

-- One compact revision per id. Replacing a row allocates a new monotonic number.
-- A missing bookmark joined to revisions is a tombstone, including across restarts.
CREATE TABLE IF NOT EXISTS identity (
  singleton INTEGER PRIMARY KEY CHECK(singleton=1),
  library TEXT NOT NULL
) STRICT;
INSERT OR IGNORE INTO identity VALUES (1,lower(hex(randomblob(16))));
CREATE TABLE IF NOT EXISTS revisions (
  rev INTEGER PRIMARY KEY AUTOINCREMENT,
  bookmark INTEGER NOT NULL UNIQUE
) STRICT;
CREATE TRIGGER IF NOT EXISTS new_bookmark AFTER INSERT ON bookmarks BEGIN
  INSERT OR REPLACE INTO revisions(bookmark) VALUES(NEW.id);
END;
CREATE TRIGGER IF NOT EXISTS edit_bookmark AFTER UPDATE ON bookmarks BEGIN
  INSERT OR REPLACE INTO revisions(bookmark) VALUES(NEW.id);
END;
CREATE TRIGGER IF NOT EXISTS drop_bookmark AFTER DELETE ON bookmarks BEGIN
  INSERT OR REPLACE INTO revisions(bookmark) VALUES(OLD.id);
END;
