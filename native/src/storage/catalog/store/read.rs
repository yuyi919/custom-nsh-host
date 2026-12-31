use super::*;
use rusqlite::Row;

const METADATA: &str = "id,title,attributes,created_at,rev,body IS NOT NULL,issue";

impl Catalog {
    fn entry(&self, row: &Row<'_>) -> Result<CatalogEntry> {
        let id: Id = row.get(0)?;
        let mut q = self.db.prepare_cached(
            "SELECT role,object_key,width,height FROM attachments WHERE document=?1 ORDER BY role",
        )?;
        let mut rows = q.query([id])?;
        let mut files = Vec::new();
        while let Some(file) = rows.next()? {
            let key: String = file.get(1)?;
            let path = self.objects.path(&key)?;
            files.push(CatalogObject {
                role: file.get(0)?,
                hash: key[..64].to_owned(),
                path: path.to_string_lossy().into_owned(),
                width: file.get(2)?,
                height: file.get(3)?,
            });
        }
        Ok(CatalogEntry {
            id,
            title: row.get(1)?,
            attributes: row.get(2)?,
            created_at: row.get(3)?,
            rev: row.get(4)?,
            ready: row.get(5)?,
            issue: row.get(6)?,
            slugs: slugs(&self.db, id)?,
            files,
        })
    }

    pub fn list(&self, before: Id, limit: u32) -> Result<CatalogList> {
        ensure!((1..=200).contains(&limit), "limit must be 1–200");
        let mut q = self.db.prepare_cached(&format!(
            "SELECT {METADATA} FROM documents
            WHERE deleted=0 AND (?1=0 OR id<?1) ORDER BY id DESC LIMIT ?2"
        ))?;
        let mut rows = q.query(params![before, limit])?;
        let mut items = Vec::new();
        while let Some(row) = rows.next()? {
            items.push(self.entry(row)?);
        }
        Ok(CatalogList {
            items,
            rev: watermark(&self.db)? as f64,
        })
    }

    pub fn get(&self, id: Id, page: u32) -> Result<CatalogPage> {
        let offset = page.checked_mul(PAGE_CHARS).context("页码无效")?;
        let mut q = self.db.prepare_cached(&format!(
            "SELECT {METADATA},coalesce(length(body),0),substr(body,?2+1,?3)
            FROM documents WHERE id=?1 AND deleted=0"
        ))?;
        let mut rows = q.query(params![id, offset, PAGE_CHARS])?;
        let row = rows.next()?.context("记录不存在或已删除")?;
        let pages = row.get::<_, u32>(7)?.div_ceil(PAGE_CHARS).max(1);
        ensure!(page < pages, "页码无效");
        Ok(CatalogPage {
            entry: self.entry(row)?,
            body: row.get(8)?,
            pages,
        })
    }

    /// Verified copies keep processor writes away from the immutable store.
    pub fn stage(&self, id: Id, dest: &Path, roles: &[String]) -> Result<serde_json::Value> {
        ensure!(
            (1..=8).contains(&roles.len()) && roles.iter().all(|s| valid_name(s)),
            "select one to eight valid attachment roles"
        );
        exists(&self.db, id)?;
        let mut q = self
            .db
            .prepare("SELECT role,object_key FROM attachments WHERE document=?1")?;
        let mut rows = q.query([id])?;
        let mut names = serde_json::Map::new();
        while let Some(row) = rows.next()? {
            let role: String = row.get(0)?;
            if !roles.contains(&role) {
                continue;
            }
            let key: String = row.get(1)?;
            // Only verified inputs may leave the CAS. The processor decides which
            // requested roles are required and can still use intact siblings.
            let Ok(data) = self.objects.read(&key) else {
                continue;
            };
            let file = Attachment {
                role: role.clone(),
                format: key[65..].to_string(),
            }
            .filename()?;
            fs::write(dest.join(&file), data)?;
            names.insert(role, file.into());
        }
        Ok(names.into())
    }
}

impl CatalogStore for Catalog {
    fn snapshot(&self) -> Result<Box<dyn CatalogSnapshot + '_>> {
        Ok(Box::new(self.db.unchecked_transaction()?))
    }
}

impl CatalogSnapshot for Transaction<'_> {
    fn watermark(&self) -> Result<Watermark> {
        let library =
            self.query_row("SELECT library FROM identity WHERE singleton=1", [], |r| {
                r.get(0)
            })?;
        Ok(Watermark {
            library,
            rev: watermark(self)?,
        })
    }
    fn stamp(&self, rev: Revision) -> Result<Option<Stamp>> {
        Ok(self
            .query_row(
                "SELECT stamp FROM revision_stamps WHERE rev=?1",
                [rev],
                |r| r.get(0),
            )
            .optional()?)
    }
    fn changes(&self, after: Revision, through: Revision, limit: u32) -> Result<Vec<Change>> {
        let mut q = self.prepare_cached(
            "SELECT id,rev,deleted,title,coalesce(body,'') FROM documents
            WHERE rev>?1 AND rev<=?2 ORDER BY rev LIMIT ?3",
        )?;
        let mut rows = q.query(params![after, through, limit])?;
        let mut codes = self.prepare_cached("SELECT slot,bits FROM codes WHERE document=?1")?;
        let mut out = Vec::new();
        let mut bytes = 0usize;
        while let Some(row) = rows.next()? {
            let id: Id = row.get(0)?;
            let document = if row.get::<_, bool>(2)? {
                None
            } else {
                let body: String = row.get(4)?;
                let features: Vec<(u32, Vec<u8>)> = codes
                    .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<rusqlite::Result<_>>()?;
                bytes += body.len() + features.iter().map(|(_, b)| b.len()).sum::<usize>();
                Some(Document {
                    title: row.get(3)?,
                    body,
                    slugs: slugs(self, id)?,
                    codes: features,
                })
            };
            out.push(Change {
                id,
                rev: row.get(1)?,
                document,
            });
            if bytes >= 2 << 20 {
                break;
            }
        }
        Ok(out)
    }
}
