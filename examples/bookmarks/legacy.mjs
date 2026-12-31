// Opt-in, one-shot, read-only v1/v2 export. No SQL or legacy paths cross the NSH bridge.
import { copyFileSync, lstatSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

export async function stageLegacy(directory, privateRoot) {
  const { DatabaseSync } = await import("node:sqlite");
  const root = resolve(directory);
  const records = join(privateRoot, "old-records");
  mkdirSync(records, { mode: 0o700 });
  // Even a read-only SQLite connection can create shared memory alongside a
  // WAL. Open a private copy only. The legacy writer must be stopped first.
  const catalog = join(root, "library.sqlite");
  const identity = join(root, "library.id");
  if (!lstatSync(identity).isFile() || lstatSync(identity).size !== 32)
    throw Error("Expected a regular Folio library.id file");
  const snapshot = join(privateRoot, "legacy.sqlite");
  const stamp = file => {
    const stat = lstatSync(file, { throwIfNoEntry: false, bigint: true });
    if (!stat) return null;
    if (!stat.isFile()) throw Error("Expected a regular local SQLite file");
    return [stat.ino, stat.size, stat.mtimeNs].join("-");
  };
  const before = [stamp(catalog), stamp(catalog + "-wal")];
  copyFileSync(catalog, snapshot);
  if (before[1]) copyFileSync(catalog + "-wal", snapshot + "-wal");
  if (before[0] !== stamp(catalog) || before[1] !== stamp(catalog + "-wal"))
    throw Error("Legacy catalog changed while copying. Exit the old app and retry.");
  const db = new DatabaseSync(snapshot, { readOnly: true, allowExtension: false });
  try {
    db.exec("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; BEGIN;");
    const version = db.prepare("PRAGMA user_version").get().user_version;
    if (version !== 1 && version !== 2) throw Error("Expected a Folio v1/v2 archive.");
    const library = db.prepare("SELECT library FROM identity WHERE singleton=1").get()?.library;
    if (!/^[a-f0-9]{32}$/.test(library) || readFileSync(identity, "utf8") !== library)
      throw Error("The legacy SQLite catalog and library.id do not match.");
    const rows = db.prepare("SELECT id,title,url,original_url,options,slugs,created_at,source,dom,mhtml,photo,markdown FROM bookmarks ORDER BY id");
    const ids = [];
    for (const row of rows.iterate()) {
      const { id, title, url, source, dom, mhtml, photo } = row;
      if (!Number.isInteger(id) || id < 1 || id > 0xffff_ffff) throw Error("Invalid legacy id");
      ids.push(id);
      // Keep an invalid entry in the manifest but omit its payload. The importer
      // reports it individually and continues with the next archive.
      let slugs, options;
      try {
        slugs = JSON.parse(row.slugs);
        options = JSON.parse(row.options);
      } catch { continue; }
      if (!Array.isArray(slugs) || !options || typeof options !== "object") continue;
      const record = {
        title, body: row.markdown, slugs,
        attributes: { url, originalUrl: row.original_url, options,
          legacy: library + "/" + id, archivedAt: row.created_at },
      };
      writeFileSync(join(records, id + ".json"), JSON.stringify({source,dom,mhtml,photo,record}),
        { mode: 0o600, flag: "wx" });
    }
    return { library, ids, env: { FOLIO_LEGACY_RECORDS: records, FOLIO_LEGACY_ROOT: root } };
  } finally {
    db.close();
  }
}
