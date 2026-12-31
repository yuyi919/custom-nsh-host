-- One namespace per library and per process lock. Only this database is authoritative.
CREATE TABLE identity (
  singleton INTEGER PRIMARY KEY CHECK(singleton = 1), library TEXT NOT NULL
) STRICT;
INSERT INTO identity VALUES(1, lower(hex(randomblob(16))));

-- Bounded branch witnesses distinguish equally numbered changes in restored backups.
CREATE TABLE revision_stamps (
  rev INTEGER PRIMARY KEY AUTOINCREMENT CHECK(rev <= 9007199254740991),
  stamp BLOB NOT NULL CHECK(length(stamp) = 16)
) STRICT;
CREATE TABLE documents (
  id INTEGER PRIMARY KEY AUTOINCREMENT CHECK(id BETWEEN 1 AND 4294967295),
  title TEXT NOT NULL, attributes TEXT NOT NULL, created_at INTEGER NOT NULL,
  body TEXT, issue TEXT, thumbnail BLOB CHECK(length(thumbnail) <= 32768),
  rev INTEGER NOT NULL UNIQUE, deleted INTEGER NOT NULL DEFAULT 0 CHECK(deleted IN (0,1))
) STRICT;

-- The key is <BLAKE3>.<format>. Anchors survive tombstones, unreferenced bytes do not.
CREATE TABLE attachments (
  document INTEGER NOT NULL REFERENCES documents(id),
  role TEXT NOT NULL, object_key TEXT NOT NULL, width INTEGER, height INTEGER,
  PRIMARY KEY(document, role)
) STRICT;
CREATE TABLE tags (
  document INTEGER NOT NULL REFERENCES documents(id), slug TEXT NOT NULL,
  origin TEXT NOT NULL, actor TEXT NOT NULL, rev INTEGER NOT NULL,
  deleted INTEGER NOT NULL DEFAULT 0, PRIMARY KEY(document, slug)
) STRICT;
CREATE INDEX live_paths ON tags(slug,document) WHERE deleted=0;
CREATE TABLE edges (
  src_id INTEGER NOT NULL REFERENCES documents(id),
  dst_id INTEGER NOT NULL REFERENCES documents(id),
  kind TEXT NOT NULL, note TEXT NOT NULL, origin TEXT NOT NULL, actor TEXT NOT NULL,
  rev INTEGER NOT NULL, deleted INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY(src_id,dst_id,kind), CHECK(src_id <> dst_id)
) STRICT;
CREATE INDEX incoming ON edges(dst_id,src_id) WHERE deleted=0;

-- slot is a namespace-local surrogate for the entire tuple, never just the model name.
CREATE TABLE spaces (
  slot INTEGER PRIMARY KEY CHECK(slot BETWEEN 1 AND 4294967295),
  space_id TEXT NOT NULL, encoding_version INTEGER NOT NULL, width INTEGER NOT NULL,
  UNIQUE(space_id,encoding_version,width)
) STRICT;
INSERT INTO spaces VALUES
  (1,'host.lexical',1,196608),
  (2,'host.pixels',1,1048839),
  (3,'host.clip-vit-b32',1,2236416);
CREATE TABLE codes (
  document INTEGER NOT NULL REFERENCES documents(id),
  slot INTEGER NOT NULL REFERENCES spaces(slot), bits BLOB NOT NULL,
  PRIMARY KEY(document,slot)
) STRICT;
PRAGMA user_version=1;
