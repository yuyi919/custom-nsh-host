-- Even valid backups can fork with the same library id, document id and rev.
-- A short, bounded witness log distinguishes these histories without storing
-- a second copy of the documents. Falling off the log simply forces replay.
CREATE TABLE revision_stamps (
  rev INTEGER PRIMARY KEY,
  stamp BLOB NOT NULL CHECK(length(stamp) = 16)
) STRICT;
INSERT INTO revision_stamps
  SELECT rev, randomblob(16) FROM revisions
  WHERE rev > (SELECT max(rev) FROM revisions) - 16384;
CREATE TRIGGER stamp_revision AFTER INSERT ON revisions BEGIN
  INSERT INTO revision_stamps VALUES(NEW.rev, randomblob(16));
  DELETE FROM revision_stamps WHERE rev <= NEW.rev - 16384;
END;
PRAGMA user_version=2;
