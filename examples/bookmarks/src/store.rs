use crate::catalog::{
    CatalogSnapshot, CatalogStore, CatalogWriter, Change, Document, Revision, Stamp, Visual,
    Watermark,
};
use crate::index::features;
use crate::{
    clean,
    model::{Bookmark, Capture, Detail, Id, ImageRef, Snapshot, normalize_slugs},
    objects::Objects,
};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};
use std::{
    collections::HashSet,
    fs::{self, File},
    path::Path,
    sync::Arc,
    time::Duration,
};

const COLUMNS: &str =
    "id,title,url,slugs,created_at,photo,width,height,markdown IS NOT NULL AS ready,issue";
const PAGE_CHARS: u32 = 12_000;

pub(crate) struct Writer {
    db: Connection,
    objects: Objects,
    // Dropped last. No second application may sweep files while this writer is staging them.
    _lock: Arc<File>,
}

pub(crate) struct Reader {
    db: Connection,
    objects: Objects,
    // Other threads keep the lock through shutdown, including if the writer exits early.
    _lock: Arc<File>,
}

struct ReadView<'a>(rusqlite::Transaction<'a>);

impl Writer {
    pub fn open(root: &Path) -> Result<Self> {
        crate::objects::private_root(root)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(root.join("writer.lock"))?;
        lock.try_lock().context("此书签库正在使用中")?;
        let objects = Objects::open(root)?;
        let path = root.join("library.sqlite");
        let identity = root.join("library.id");
        let has_files = objects.has_files()? || identity.try_exists()?;
        let restore = "归档目录与 SQLite 库不匹配，已停止清理。请从同一备份恢复完整目录";
        ensure!(!has_files || path.is_file(), restore);
        let db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(3))?;
        let version: i32 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
        ensure!(matches!(version, 0..=2), "书签库需要更新版本的应用");
        ensure!(version != 0 || !has_files, restore);
        db.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA temp_store=MEMORY;",
        )?;
        if version == 0 {
            let tx = db.unchecked_transaction()?;
            tx.execute_batch(include_str!("schema.sql"))?;
            tx.commit()?;
        }
        // Never silently initialize or sweep a partially restored library.
        let id: String = db.query_row("SELECT library FROM identity", [], |r| r.get(0))?;
        if identity.try_exists()? {
            ensure!(fs::read_to_string(&identity)? == id, restore);
        } else {
            ensure!(!has_files, restore);
            let mut marker = tempfile::NamedTempFile::new_in(root)?;
            std::io::Write::write_all(&mut marker, id.as_bytes())?;
            marker.as_file().sync_all()?;
            marker.persist_noclobber(&identity)?;
        }
        if version < 2 {
            let tx = db.unchecked_transaction()?;
            tx.execute_batch(include_str!("stamps.sql"))?;
            tx.commit()?;
        }
        let writer = Self {
            db,
            objects,
            _lock: Arc::new(lock),
        };
        writer.try_sweep();
        Ok(writer)
    }

    pub fn reader(&self) -> Result<Reader> {
        let db = Connection::open_with_flags(
            self.db.path().context("缺少书签库路径")?,
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
        db.busy_timeout(Duration::from_secs(3))?;
        db.execute_batch("PRAGMA temp_store=MEMORY;")?;
        Ok(Reader {
            db,
            objects: self.objects.clone(),
            _lock: self._lock.clone(),
        })
    }
}

impl CatalogWriter for Writer {
    fn save(&mut self, req: &Capture, snap: Snapshot) -> Result<Id> {
        let source = self.objects.put(&snap.source, "html")?;
        let dom = self.objects.put(snap.dom.as_bytes(), "html")?;
        let mhtml = snap
            .mhtml
            .as_ref()
            .map(|s| self.objects.put(s.as_bytes(), "mhtml"))
            .transpose()?;
        let photo = snap
            .photo
            .as_ref()
            .map(|p| self.objects.put(&p.bytes, "webp"))
            .transpose()?;
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO bookmarks(title,original_url,url,slugs,options,source,dom,mhtml,photo,width,height)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![snap.title,req.url,snap.final_url,serde_json::to_string(&req.slugs)?,
                serde_json::to_string(&req.options)?,source,dom,mhtml,photo,
                snap.photo.as_ref().map(|p|p.width),snap.photo.as_ref().map(|p|p.height)],
        )?;
        let id = Id::try_from(tx.last_insert_rowid())?;
        tx.commit()?;
        Ok(id)
    }

    /// Derivatives can be retried without the browser, including after restarting the app.
    fn clean(&self, id: Id) -> Result<()> {
        let dom: String = self
            .db
            .query_row("SELECT dom FROM bookmarks WHERE id=?", [id], |r| r.get(0))?;
        let outcome = self
            .objects
            .read(&dom)
            .and_then(|bytes| clean::markdown(std::str::from_utf8(&bytes)?));
        match outcome {
            Ok(markdown) => {
                let sketch = features::encode(&features::lexical(&markdown, false))?;
                self.db.execute(
                    "UPDATE bookmarks SET markdown=?,text_sdr=?,issue=NULL WHERE id=?",
                    params![markdown, sketch, id],
                )?;
                Ok(())
            }
            Err(e) => {
                // A failed retry must not destroy a previously good derivative.
                self.db.execute(
                    "UPDATE bookmarks SET issue=? WHERE id=?",
                    params![e.to_string(), id],
                )?;
                Err(e)
            }
        }
    }

    fn picture(&self, id: Id) -> Result<Option<Vec<u8>>> {
        let photo: Option<String> =
            self.db
                .query_row("SELECT photo FROM bookmarks WHERE id=?", [id], |r| r.get(0))?;
        photo.map(|p| self.objects.read(&p)).transpose()
    }

    fn save_visual(&self, id: Id, visual: &Visual) -> Result<()> {
        // Source objects are immutable. Missing optional weights must not discard
        // an existing semantic code for the exact same image.
        let count = self.db.execute(
            "UPDATE bookmarks SET thumbnail=?,image_sdr=?,clip_sdr=coalesce(?,clip_sdr)
             WHERE id=? AND photo IS NOT NULL",
            params![visual.thumbnail, visual.image, visual.semantic, id],
        )?;
        ensure!(count == 1, "找不到对应的截图");
        Ok(())
    }

    fn retag(&self, id: Id, paths: Vec<String>) -> Result<()> {
        let paths = normalize_slugs(paths)?;
        let n = self.db.execute(
            "UPDATE bookmarks SET slugs=? WHERE id=?",
            params![serde_json::to_string(&paths)?, id],
        )?;
        ensure!(n == 1, "收藏不存在");
        Ok(())
    }

    fn remove(&self, id: Id) -> Result<()> {
        ensure!(
            self.db.execute("DELETE FROM bookmarks WHERE id=?", [id])? == 1,
            "收藏不存在"
        );
        self.try_sweep();
        Ok(())
    }
}

impl Writer {
    fn try_sweep(&self) {
        if let Err(e) = self.gc() {
            eprintln!("部分未引用文件将在下次启动时重试清理，{e}");
        }
    }

    pub fn gc(&self) -> Result<usize> {
        let mut live = HashSet::new();
        let mut stmt = self
            .db
            .prepare("SELECT source,dom,mhtml,photo FROM bookmarks")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            for i in 0..4 {
                if let Some(name) = row.get::<_, Option<String>>(i)? {
                    live.insert(name);
                }
            }
        }
        self.objects.sweep(&live)
    }
}

impl Reader {
    fn item(&self, row: &Row<'_>) -> Result<Bookmark> {
        let photo = match row.get::<_, Option<String>>("photo")? {
            None => None,
            Some(name) => Some(ImageRef {
                path: self.objects.path(&name)?,
                width: row.get("width")?,
                height: row.get("height")?,
            }),
        };
        Ok(Bookmark {
            id: row.get("id")?,
            title: row.get("title")?,
            url: row.get("url")?,
            slugs: serde_json::from_str(&row.get::<_, String>("slugs")?)?,
            created_at: row.get("created_at")?,
            photo,
            ready: row.get("ready")?,
            issue: row.get("issue")?,
        })
    }
}

impl CatalogStore for Reader {
    fn list(&self) -> Result<(Vec<Bookmark>, Watermark)> {
        let snapshot = self.snapshot()?;
        let mut stmt = self
            .db
            .prepare(&format!("SELECT {COLUMNS} FROM bookmarks ORDER BY id DESC"))?;
        let mut rows = stmt.query([])?;
        let mut items = Vec::new();
        while let Some(row) = rows.next()? {
            items.push(self.item(row)?);
        }
        Ok((items, snapshot.watermark()?))
    }

    fn detail(&self, id: Id, page: u32) -> Result<Detail> {
        let offset = page.checked_mul(PAGE_CHARS).context("页码无效")?;
        let mut stmt = self.db.prepare(&format!(
            "SELECT {COLUMNS}, source,dom,mhtml,original_url,options,
             substr(markdown,?2+1,?3) AS chunk, coalesce(length(markdown),0) AS chars
             FROM bookmarks WHERE id=?1"
        ))?;
        let mut rows = stmt.query(params![id, offset, PAGE_CHARS])?;
        let row = rows.next()?.context("收藏不存在")?;
        let pages = row.get::<_, u32>("chars")?.div_ceil(PAGE_CHARS).max(1);
        ensure!(page < pages, "页码无效");
        Ok(Detail {
            bookmark: self.item(row)?,
            original_url: row.get("original_url")?,
            source_path: self.objects.path(&row.get::<_, String>("source")?)?,
            dom_path: self.objects.path(&row.get::<_, String>("dom")?)?,
            mhtml_path: row
                .get::<_, Option<String>>("mhtml")?
                .map(|p| self.objects.path(&p))
                .transpose()?,
            options: serde_json::from_str(&row.get::<_, String>("options")?)?,
            markdown: row.get("chunk")?,
            pages,
        })
    }

    fn snapshot(&self) -> Result<Box<dyn CatalogSnapshot + '_>> {
        Ok(Box::new(ReadView(self.db.unchecked_transaction()?)))
    }
}

impl CatalogSnapshot for ReadView<'_> {
    fn stamp(&self, rev: Revision) -> Result<Option<Stamp>> {
        Ok(self
            .0
            .query_row(
                "SELECT stamp FROM revision_stamps WHERE rev=?",
                [rev],
                |r| r.get(0),
            )
            .optional()?)
    }

    fn watermark(&self) -> Result<Watermark> {
        Ok(self.0.query_row(
            "SELECT library,coalesce((SELECT max(rev) FROM revisions),0) FROM identity",
            [],
            |r| {
                Ok(Watermark {
                    library: r.get(0)?,
                    rev: r.get(1)?,
                })
            },
        )?)
    }
    fn changes(&self, after: Revision, through: Revision, limit: u32) -> Result<Vec<Change>> {
        let mut stmt = self.0.prepare(
            "SELECT r.rev,r.bookmark,b.title,b.markdown,b.slugs,b.text_sdr,b.image_sdr,b.clip_sdr
             FROM revisions r LEFT JOIN bookmarks b ON r.bookmark=b.id
             WHERE r.rev>?1 AND r.rev<=?2 ORDER BY r.rev LIMIT ?3",
        )?;
        let mut rows = stmt.query(params![after, through, limit])?;
        let mut result = Vec::new();
        // Bound expansion of CJK n-grams and writer-queue copies for large pages.
        // One maximum-size page may exceed this soft budget on its own.
        let mut bytes = 0;
        const BATCH_BYTES: usize = 2 << 20;
        while let Some(r) = rows.next()? {
            let document = match r.get::<_, Option<String>>(2)? {
                None => None,
                Some(title) => Some(Document {
                    title,
                    body: r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    slugs: serde_json::from_str(&r.get::<_, String>(4)?)?,
                    text_sdr: r.get::<_, Option<Vec<u8>>>(5)?.unwrap_or_default(),
                    image_sdr: r.get::<_, Option<Vec<u8>>>(6)?.unwrap_or_default(),
                    clip_sdr: r.get::<_, Option<Vec<u8>>>(7)?.unwrap_or_default(),
                }),
            };
            if let Some(doc) = &document {
                bytes += doc.body.len();
                if bytes > BATCH_BYTES && !result.is_empty() {
                    break;
                }
            }
            result.push(Change {
                rev: r.get(0)?,
                id: r.get(1)?,
                document,
            });
        }
        Ok(result)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::Options;

    #[test]
    fn incomplete_restore_must_never_sweep_objects() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("library");
        let mut w = Writer::open(&root)?;
        let (r, d) = sample("survivor");
        let id = w.save(&r, d)?;
        let file = w.reader()?.detail(id, 0)?.source_path;
        drop(w);
        let db = root.join("library.sqlite");
        fs::rename(&db, dir.path().join("backup"))?;
        assert!(Writer::open(&root).is_err());
        assert!(!db.exists() && file.exists());
        fs::write(&db, [])?;
        assert!(Writer::open(&root).is_err());
        fs::remove_file(&db)?;
        let other = dir.path().join("other");
        drop(Writer::open(&other)?);
        fs::copy(other.join("library.sqlite"), &db)?;
        assert!(Writer::open(&root).is_err());
        assert_eq!(fs::read_to_string(file)?, "survivor");
        Ok(())
    }

    #[test]
    fn committed_tombstone_survives_process_exit() -> Result<()> {
        use crate::child::Child;
        use std::process::Command;
        const KEY: &str = "NSH_BOOKMARKS_TEST_ABRUPT_ROOT";
        if let Some(path) = std::env::var_os(KEY) {
            let mut w = Writer::open(Path::new(&path))?;
            let (r, d) = sample("before exit");
            let id = w.save(&r, d)?;
            w.remove(id)?;
            w.db.execute_batch("BEGIN; INSERT INTO revisions(bookmark) VALUES (999);")?;
            // Deliberately skip destructors and leave an uncommitted WAL transaction.
            std::process::exit(0);
        }
        let root = tempfile::tempdir()?;
        let mut cmd = Command::new(std::env::current_exe()?);
        cmd.args([
            "--exact",
            "store::tests::committed_tombstone_survives_process_exit",
        ])
        .env(KEY, root.path());
        let mut child = Child::spawn(cmd)?;
        let until = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(status) = child.status()? {
                assert!(status.success());
                break;
            }
            ensure!(std::time::Instant::now() < until, "子进程未退出");
            std::thread::sleep(Duration::from_millis(20));
        }
        let w = Writer::open(root.path())?;
        let rd = w.reader()?;
        assert_eq!(rd.snapshot()?.watermark()?.rev, 2);
        let changes = rd.snapshot()?.changes(0, 2, 10)?;
        assert_eq!(changes.len(), 1);
        assert!(changes[0].document.is_none());
        Ok(())
    }

    #[test]
    fn stable_snapshot_across_concurrent_writes_and_bounded_batches() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut w = Writer::open(root.path())?;
        let rd = w.reader()?;
        let (r, d) = sample("<p>old</p>");
        let id = w.save(&r, d)?;
        let (r, d) = sample("<p>new</p>");
        w.save(&r, d)?;
        w.db.execute("UPDATE bookmarks SET markdown=?", ["a".repeat(1_100_000)])?;
        let frozen = rd.snapshot()?;
        let end = frozen.watermark()?.rev;
        let token = frozen.stamp(end)?.unwrap();
        let first = frozen.changes(0, end, 64)?;
        assert_eq!(first.len(), 1);
        w.retag(id, vec!["changed".into()])?;
        w.remove(2)?;
        assert_eq!(frozen.watermark()?.rev, end);
        assert_eq!(frozen.changes(first[0].rev, end, 64)?[0].id, 2);
        drop(frozen);
        let latest = rd.snapshot()?;
        assert!(latest.watermark()?.rev > end);
        assert_eq!(latest.stamp(end)?, Some(token));
        drop(latest);
        drop(w);
        assert!(Writer::open(root.path()).is_err());
        drop(rd);
        drop(Writer::open(root.path())?);
        Ok(())
    }

    #[test]
    fn revisions_coalesce_and_survive_rollback_delete_and_reopen() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut w = Writer::open(root.path())?;
        let rd = w.reader()?;
        let base = rd.snapshot()?.watermark()?;
        assert_eq!(base.rev, 0);
        let (r, d) = sample("<article>rev</article>");
        let id = w.save(&r, d)?;
        let first = rd.snapshot()?.watermark()?.rev;
        w.clean(id)?;
        let second = rd.snapshot()?.watermark()?.rev;
        w.retag(id, vec!["one/two".into()])?;
        let latest = rd.snapshot()?.watermark()?.rev;
        assert!(first > 0 && second > first && latest > second);
        let changes = rd.snapshot()?.changes(first, latest, 100)?;
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].rev, latest);
        assert_eq!(changes[0].document.as_ref().unwrap().slugs, ["one/two"]);
        w.db.execute_batch("BEGIN; DELETE FROM bookmarks; ROLLBACK;")?;
        assert_eq!(rd.snapshot()?.watermark()?.rev, latest);
        drop(rd);
        w.remove(id)?;
        drop(w);
        let mut w = Writer::open(root.path())?;
        let rd = w.reader()?;
        let now = rd.snapshot()?.watermark()?;
        assert_eq!(base.library, now.library);
        assert!(now.rev > latest);
        let tombstones = rd.snapshot()?.changes(latest, now.rev, 1)?;
        assert_eq!(tombstones[0].id, id);
        assert!(tombstones[0].document.is_none());
        let (r, d) = sample("again");
        assert!(w.save(&r, d)? > id);
        Ok(())
    }

    pub(crate) fn sample(dom: &str) -> (Capture, Snapshot) {
        let url = String::from("https://example.invalid/");
        let capture = Capture {
            url: url.clone(),
            slugs: vec![],
            options: Options::default(),
        };
        let snapshot = Snapshot {
            title: "Sample".into(),
            final_url: url,
            source: dom.as_bytes().to_owned(),
            dom: dom.to_owned(),
            mhtml: None,
            photo: None,
        };
        (capture, snapshot)
    }

    #[test]
    fn shared_objects_survive_deletion_restart_and_failed_derivation() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut writer = Writer::open(root.path())?;
        assert!(Writer::open(root.path()).is_err());
        let (r, d) = sample("<p>归档</p>");
        let a = writer.save(&r, d)?;
        let (r, d) = sample("<p>归档</p>");
        let b = writer.save(&r, d)?;
        let item = writer.reader()?.detail(a, 0)?;
        assert!(item.markdown.is_none());
        assert_eq!(item.source_path, item.dom_path);
        assert_eq!(fs::read_dir(root.path().join("pages"))?.count(), 1);
        writer.remove(a)?;
        assert!(item.source_path.exists());
        let unused = writer.objects.put(b"orphan", "html")?;
        let user_file = root.path().join("pages/leave-me.html");
        fs::write(&user_file, "user")?;
        drop(writer);
        let writer = Writer::open(root.path())?;
        assert!(!writer.objects.path(&unused)?.exists() && user_file.exists());
        writer.clean(b)?;
        fs::write(&item.source_path, b"bad")?;
        assert!(writer.clean(b).is_err());
        let kept = writer.reader()?.detail(b, 0)?;
        assert_eq!(kept.markdown.as_deref(), Some("归档"));
        assert!(kept.bookmark.issue.is_some());
        writer.remove(b)?;
        assert!(!item.source_path.exists());
        Ok(())
    }

    #[test]
    fn slugs_are_virtual_and_markdown_is_paginated() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut w = Writer::open(root.path())?;
        let (r, d) = sample(&"中".repeat(12001));
        let id = w.save(&r, d)?;
        w.retag(
            id,
            vec![" dev / rust ".into(), "design/ui".into(), "dev/rust".into()],
        )?;
        for bad in ["/a", "a/", "../b", "a/./c", "a//b", "a\\b"] {
            assert!(w.retag(id, vec![bad.into()]).is_err());
        }
        w.clean(id)?;
        let rd = w.reader()?;
        assert_eq!(rd.list()?.0[0].slugs, ["design/ui", "dev/rust"]);
        assert_eq!(rd.detail(id, 1)?.markdown.as_deref(), Some("中"));
        assert!(rd.detail(id, 2).is_err());
        assert!(!root.path().join("dev").exists());
        Ok(())
    }
}
