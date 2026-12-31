//! SQLite owns every committed state. Only the catalog worker calls these methods.
use super::{
    features,
    model::*,
    objects::{Objects, check_file, directory},
};
use crate::storage::{sdr::Sdr, sqlite};
use anyhow::{Context, Result, ensure};
mod read;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

const PAGE_CHARS: u32 = 12_000;
const BODY_LIMIT: usize = 4 << 20;
const DB: &str = "catalog.sqlite";

pub(super) struct Catalog {
    db: Connection,
    objects: Objects,
    pub root: PathBuf,
    // Dropped after SQLite and the index. Never resize an Env across processes.
    _lock: File,
}

fn next(db: &Transaction<'_>) -> Result<Revision> {
    let rev = db.query_row(
        "INSERT INTO revision_stamps(stamp) VALUES(randomblob(16)) RETURNING rev",
        [],
        |r| r.get(0),
    )?;
    db.execute("DELETE FROM revision_stamps WHERE rev<=?1-16384", [rev])?;
    Ok(rev)
}

fn watermark(db: &Connection) -> Result<Revision> {
    Ok(db.query_row(
        "SELECT coalesce(max(rev),0) FROM revision_stamps",
        [],
        |r| r.get(0),
    )?)
}

fn exists(db: &Connection, id: Id) -> Result<()> {
    ensure!(
        db.prepare("SELECT 1 FROM documents WHERE id=?1 AND deleted=0")?
            .exists([id])?,
        "记录不存在或已删除"
    );
    Ok(())
}

fn slugs(db: &Connection, id: Id) -> Result<Vec<String>> {
    let mut q =
        db.prepare_cached("SELECT slug FROM tags WHERE document=?1 AND deleted=0 ORDER BY slug")?;
    Ok(q.query_map([id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

fn set_tags(
    tx: &Transaction<'_>,
    id: Id,
    tags: &[String],
    origin: &str,
    actor: &str,
    rev: Revision,
) -> Result<()> {
    provenance(origin, actor)?;
    for previous in slugs(tx, id)? {
        if !tags.contains(&previous) {
            tx.execute("UPDATE tags SET deleted=1, rev=?3, origin=?4, actor=?5 WHERE document=?1 AND slug=?2",
                params![id,previous,rev,origin,actor])?;
        }
    }
    for tag in tags {
        tx.execute("INSERT INTO tags(document,slug,origin,actor,rev) VALUES(?1,?2,?3,?4,?5)
            ON CONFLICT(document,slug) DO UPDATE SET origin=?3,actor=?4,rev=?5,deleted=0 WHERE deleted<>0",
            params![id,tag,origin,actor,rev])?;
    }
    Ok(())
}

fn set_code(tx: &Transaction<'_>, id: Id, slot: u32, code: &[u8]) -> Result<()> {
    tx.execute(
        "INSERT OR REPLACE INTO codes(document,slot,bits) VALUES(?1,?2,?3)",
        params![id, slot, code],
    )?;
    Ok(())
}

fn sketch(tx: &Transaction<'_>, id: Id) -> Result<()> {
    let text: String = tx.query_row(
        "SELECT title||' '||coalesce(body,'') FROM documents WHERE id=?1",
        [id],
        |r| r.get(0),
    )?;
    let combined = format!("{} {}", text, slugs(tx, id)?.join(" "));
    set_code(
        tx,
        id,
        LEXICAL,
        &features::encode(&features::lexical(&combined, false))?,
    )
}

impl Catalog {
    pub fn open(parent: &Path) -> Result<Self> {
        let root = directory(parent, "catalog")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
        }
        let lock_path = root.join("writer.lock");
        check_file(&lock_path)?;
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        lock.try_lock().context("目录已被另一个实例打开")?;
        let objects = Objects::open(&root)?;
        let marker = root.join("library.id");
        check_file(&marker)?;
        let occupied = objects.has_files()? || marker.try_exists()?;
        let restore = "目录和对象库身份不匹配，请从一份完整备份恢复";
        ensure!(!occupied || root.join(DB).is_file(), restore);
        let mut db = sqlite::open_local(&root, DB, !occupied).map_err(anyhow::Error::msg)?;
        let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        ensure!(
            version == 1 || (version == 0 && !occupied),
            "unknown or incomplete catalog"
        );
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;")?;
        if version == 0 {
            let tx = db.transaction()?;
            tx.execute_batch(include_str!("schema.sql"))?;
            tx.commit()?;
        }
        let identity: String =
            db.query_row("SELECT library FROM identity WHERE singleton=1", [], |r| {
                r.get(0)
            })?;
        if marker.try_exists()? {
            ensure!(
                fs::metadata(&marker)?.len() == 32 && fs::read_to_string(&marker)? == identity,
                restore
            );
        } else {
            ensure!(!occupied && watermark(&db)? == 0, restore);
            let mut file = tempfile::NamedTempFile::new_in(&root)?;
            file.write_all(identity.as_bytes())?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&marker)?;
        }
        let this = Self {
            db,
            objects,
            root,
            _lock: lock,
        };
        this.try_sweep();
        Ok(this)
    }

    fn try_sweep(&self) {
        // Orphan cleanup must never turn a successful commit into an apparent failure.
        let sweep = || -> Result<()> {
            let mut stmt=self.db.prepare("SELECT DISTINCT object_key FROM attachments a JOIN documents d ON d.id=a.document WHERE d.deleted=0")?;
            let live = stmt
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<HashSet<_>>>()?;
            for key in &live {
                self.objects.path(key)?;
            }
            self.objects.sweep(&live)?;
            Ok(())
        };
        if sweep().is_err() {
            eprintln!("LocalCatalog: deferred object cleanup");
        }
    }

    pub fn insert(&mut self, input: CatalogInput, stage: Option<&Path>) -> Result<Id> {
        self.insert_checked(input, stage, || Ok(()))
    }

    // Preparing an immutable attachment may take longer than the tool itself.
    // Cancellation wins until commit. Orphaned CAS objects join normal GC.
    pub fn insert_checked(
        &mut self,
        input: CatalogInput,
        stage: Option<&Path>,
        active: impl Fn() -> Result<()>,
    ) -> Result<Id> {
        let tags = normalize_slugs(input.slugs)?;
        let attributes = serde_json::to_string(&input.attributes)?;
        ensure!(
            input.attributes.is_object() && attributes.len() <= 32768,
            "expected a JSON object of at most 32 KiB"
        );
        ensure!(
            valid_text(&input.title, 4096)
                && input
                    .body
                    .as_ref()
                    .is_none_or(|b| valid_text(b, BODY_LIMIT)),
            "invalid title or body"
        );
        ensure!(input.files.len() <= 8, "too many attachments");
        let mut files = Vec::new();
        let mut visual = None;
        let mut total = 0u64;
        for file in input.files {
            active()?;
            let path = stage
                .context("attachments require an import tool")?
                .join(file.filename()?);
            check_file(&path)?;
            let len = fs::metadata(&path)?.len();
            total = total.checked_add(len).context("invalid attachment size")?;
            ensure!(
                len <= 96 << 20 && total <= 256 << 20,
                "attachment limit exceeded"
            );
            let data = fs::read(path)?;
            let key = self.objects.put(&data, &file.format)?;
            let (w, h) = if file.role == "photo" {
                ensure!(file.format == "webp", "expected a WebP image");
                let image = features::derive(&data)?;
                let size = (Some(image.width), Some(image.height));
                visual = Some(image);
                size
            } else {
                (None, None)
            };
            files.push((file.role, key, w, h));
        }
        let tx = self.db.transaction()?;
        let rev = next(&tx)?;
        tx.execute("INSERT INTO documents(title,attributes,created_at,body,rev) VALUES(?1,?2,unixepoch(),?3,?4)",
            params![input.title,attributes,input.body,rev])?;
        let id = Id::try_from(tx.last_insert_rowid())?;
        for (role, key, width, height) in files {
            tx.execute(
                "INSERT INTO attachments VALUES(?1,?2,?3,?4,?5)",
                params![id, role, key, width, height],
            )?;
        }
        if let Some(image) = visual {
            tx.execute(
                "UPDATE documents SET thumbnail=?2 WHERE id=?1",
                params![id, image.thumbnail],
            )?;
            set_code(&tx, id, PIXELS, &image.image)?;
        }
        set_tags(&tx, id, &tags, "manual", "local", rev)?;
        sketch(&tx, id)?;
        active()?;
        tx.commit()?;
        Ok(id)
    }

    pub fn patch(
        &mut self,
        id: Id,
        patch: Patch,
        active: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        ensure!(
            patch
                .body
                .as_ref()
                .is_none_or(|body| valid_text(body, BODY_LIMIT))
                && patch.warning.as_ref().is_none_or(|s| valid_text(s, 4096)),
            "invalid transformation result"
        );
        let tx = self.db.transaction()?;
        exists(&tx, id)?;
        let rev = next(&tx)?;
        tx.execute(
            "UPDATE documents SET body=coalesce(?2,body),issue=?3,rev=?4 WHERE id=?1",
            params![id, patch.body, patch.warning, rev],
        )?;
        if patch.body.is_some() {
            sketch(&tx, id)?;
        }
        if let Some(vector) = patch.embedding {
            ensure!(
                tx.prepare("SELECT 1 FROM codes WHERE document=?1 AND slot=?2")?
                    .exists(params![id, PIXELS])?,
                "semantic image needs a photo"
            );
            set_code(
                &tx,
                id,
                SEMANTIC,
                &features::encode(&features::project(&vector)?)?,
            )?;
        }
        active()?;
        tx.commit()?;
        Ok(())
    }

    pub fn retag(&mut self, id: Id, tags: Vec<String>, origin: &str, actor: &str) -> Result<()> {
        let tags = normalize_slugs(tags)?;
        let tx = self.db.transaction()?;
        exists(&tx, id)?;
        let rev = next(&tx)?;
        set_tags(&tx, id, &tags, origin, actor, rev)?;
        tx.execute("UPDATE documents SET rev=?2 WHERE id=?1", params![id, rev])?;
        sketch(&tx, id)?;
        tx.commit()?;
        Ok(())
    }

    pub fn remove(&mut self, id: Id) -> Result<bool> {
        let tx = self.db.transaction()?;
        if !tx
            .prepare("SELECT 1 FROM documents WHERE id=?1 AND deleted=0")?
            .exists([id])?
        {
            return Ok(false);
        }
        let rev = next(&tx)?;
        tx.execute("UPDATE documents SET deleted=1,rev=?2,title='',attributes='{}',body=NULL,issue=NULL,thumbnail=NULL WHERE id=?1",params![id,rev])?;
        tx.execute(
            "UPDATE tags SET deleted=1,rev=?2 WHERE document=?1 AND deleted=0",
            params![id, rev],
        )?;
        tx.execute(
            "UPDATE edges SET deleted=1,rev=?2 WHERE (src_id=?1 OR dst_id=?1) AND deleted=0",
            params![id, rev],
        )?;
        tx.execute("DELETE FROM codes WHERE document=?1", [id])?;
        tx.commit()?;
        self.try_sweep();
        Ok(true)
    }

    pub fn set_edge(
        &mut self,
        src: Id,
        dst: Id,
        kind: &str,
        note: Option<&str>,
        origin: &str,
        actor: &str,
    ) -> Result<()> {
        ensure!(
            src != dst && valid_name(kind) && note.is_none_or(|n| valid_text(n, 4096)),
            "invalid edge"
        );
        provenance(origin, actor)?;
        let tx = self.db.transaction()?;
        exists(&tx, src)?;
        exists(&tx, dst)?;
        let rev = next(&tx)?;
        if let Some(note) = note {
            tx.execute("INSERT INTO edges(src_id,dst_id,kind,note,origin,actor,rev) VALUES(?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(src_id,dst_id,kind) DO UPDATE SET note=?4,origin=?5,actor=?6,rev=?7,deleted=0",
             params![src,dst,kind,note,origin,actor,rev])?;
        } else {
            ensure!(
                tx.execute(
                    "UPDATE edges SET deleted=1,origin=?4,actor=?5,rev=?6
             WHERE src_id=?1 AND dst_id=?2 AND kind=?3 AND deleted=0",
                    params![src, dst, kind, origin, actor, rev]
                )? == 1,
                "edge not found"
            );
        }
        tx.execute("UPDATE documents SET rev=?2 WHERE id=?1", params![src, rev])?;
        tx.commit()?;
        Ok(())
    }

    pub fn edges(&self, id: Id, offset: u32, limit: u32) -> Result<Vec<CatalogEdge>> {
        ensure!((1..=100).contains(&limit), "edge limit must be 1–100");
        exists(&self.db, id)?;
        let mut stmt = self.db.prepare(
            "SELECT src_id,dst_id,kind,note,origin,actor,rev FROM edges
            WHERE (src_id=?1 OR dst_id=?1) AND deleted=0 ORDER BY src_id,dst_id,kind LIMIT ?2 OFFSET ?3",
        )?;
        Ok(stmt
            .query_map(params![id, limit, offset], |r| {
                Ok(CatalogEdge {
                    src_id: r.get(0)?,
                    dst_id: r.get(1)?,
                    kind: r.get(2)?,
                    note: r.get(3)?,
                    origin: r.get(4)?,
                    actor: r.get(5)?,
                    rev: r.get(6)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn slot(&self, space: &str, version: u32, width: u32) -> Result<Option<u32>> {
        ensure!(
            valid_name(space) && version > 0 && width > 0,
            "invalid space name, version or width"
        );
        Ok(self
            .db
            .query_row(
                "SELECT slot FROM spaces WHERE space_id=?1 AND encoding_version=?2 AND width=?3",
                params![space, version, width],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn assign(&mut self, id: Id, space: &str, version: u32, sdr: &Sdr) -> Result<()> {
        let slot = self.slot(space, version, sdr.width)?;
        let tx = self.db.transaction()?;
        exists(&tx, id)?;
        if slot.is_none() && sdr.bits.is_empty() {
            return Ok(());
        }
        let slot = if let Some(slot) = slot {
            slot
        } else {
            tx.execute(
                "INSERT INTO spaces(space_id,encoding_version,width) VALUES(?1,?2,?3)",
                params![space, version, sdr.width],
            )?;
            u32::try_from(tx.last_insert_rowid())?
        };
        let rev = next(&tx)?;
        if sdr.bits.is_empty() {
            tx.execute(
                "DELETE FROM codes WHERE document=?1 AND slot=?2",
                params![id, slot],
            )?;
        } else {
            let mut other =
                tx.prepare("SELECT bits FROM codes WHERE document=?1 AND slot>?2 AND slot<>?3")?;
            let mut rows = other.query(params![id, SEMANTIC, slot])?;
            let mut active = sdr.bits.len();
            let mut count = 1;
            while let Some(row) = rows.next()? {
                count += 1;
                active += features::decode(row.get_ref(0)?.as_blob()?)?.len();
            }
            ensure!(
                count <= 32 && active <= 65536,
                "at most 32 user spaces and 65536 active positions per document"
            );
            set_code(&tx, id, slot, &features::encode(&sdr.bits)?)?;
        }
        tx.execute("UPDATE documents SET rev=?2 WHERE id=?1", params![id, rev])?;
        tx.commit()?;
        Ok(())
    }
}
