//! App-local documents and a contentless FTS5 index. Keep original text
//! separate from the search tokens so reads always reproduce the input.
use super::{JOBS, StorePath, check_db_file};
use nsh_core::prelude::*;
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Row, config::DbConfig, params, types::ValueRef,
};
use std::{path::Path, time::Duration};

const TITLE_BYTES: usize = 4096;
const BODY_BYTES: usize = 1024 * 1024;
const QUERY_BYTES: usize = 1024;
const MAX_RESULTS: u32 = 100;

#[derive(Debug, PartialEq, JsObject)]
pub struct SqliteDocument {
    pub id: u32,
    pub title: String,
    pub body: String,
}

#[derive(Debug, PartialEq, JsObject)]
pub struct SqliteHit {
    pub id: u32,
    pub title: String,
    pub score: f64,
}

/// A named SQLite document collection under the app data directory.
#[class]
pub struct SqliteStore {
    path: StorePath,
}

impl SqliteStore {
    // A JS handle retains only the grant. Check the directory and all files
    // again on each use, and close the connection on the worker as well.
    async fn run<T: Send + 'static>(
        this: Instance<Self>,
        job: impl FnOnce(&mut Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, String> {
        if this.is_disposed() {
            return Err("SqliteStore: disposed".into());
        }
        let path = this.with(|store| store.path.clone());
        JOBS.run(move || {
            let mut db = connect(&path.directory()?, false)?;
            job(&mut db).map_err(sql_error)
        })
        .await
    }
}

#[class]
impl SqliteStore {
    /// Open or create a collection by name.
    pub async fn open(sys: System, name: String) -> Result<Self, String> {
        let path = StorePath::new(sys, name)?;
        JOBS.run(move || {
            connect(&path.directory()?, true)?;
            Ok(Self { path })
        })
        .await
    }

    /// Atomically replace the document and index. Title ≤ 4 KiB, body ≤ 1 MiB.
    pub async fn put(
        this: Instance<Self>,
        id: u32,
        title: String,
        body: String,
    ) -> Result<(), String> {
        validate_document(&title, &body)?;
        Self::run(this, move |db| put(db, id, &title, &body)).await
    }

    /// Fetch the original id, title and body if present.
    pub async fn get(this: Instance<Self>, id: u32) -> Result<Option<SqliteDocument>, String> {
        Self::run(this, move |db| get(db, id)).await
    }

    /// Delete a document and its index entry. Returns false for an absent id.
    pub async fn remove(this: Instance<Self>, id: u32) -> Result<bool, String> {
        Self::run(this, move |db| remove(db, id)).await
    }

    /// Search a literal token phrase up to 1 KiB. Set limit to 1–100.
    /// Results use ascending BM25 score (lower is more relevant), then id.
    pub async fn search(
        this: Instance<Self>,
        query: String,
        limit: u32,
    ) -> Result<Vec<SqliteHit>, String> {
        validate_query(&query, limit)?;
        Self::run(this, move |db| search(db, &query, limit)).await
    }
}

fn validate_document(title: &str, body: &str) -> Result<(), String> {
    if title.len() > TITLE_BYTES || body.len() > BODY_BYTES {
        return Err("SqliteStore: title exceeds 4 KiB or body exceeds 1 MiB".into());
    }
    Ok(())
}

fn validate_query(query: &str, limit: u32) -> Result<(), String> {
    if query.len() > QUERY_BYTES || query.contains('\0') {
        return Err("SqliteStore: query exceeds 1 KiB or contains NUL".into());
    }
    if !(1..=MAX_RESULTS).contains(&limit) {
        return Err("SqliteStore: limit must be between 1 and 100".into());
    }
    Ok(())
}

fn sql_error(error: rusqlite::Error) -> String {
    // SQLite's extended message can contain local paths or input text.
    match error.sqlite_error() {
        Some(code) => format!("SqliteStore: {code}"),
        None => "SqliteStore: invalid database or document".into(),
    }
}

pub(super) fn open_local(
    directory: &Path,
    filename: &str,
    create: bool,
) -> Result<Connection, String> {
    for suffix in ["", "-journal", "-wal", "-shm"] {
        check_db_file(&directory.join(format!("{filename}{suffix}")))?;
    }
    let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_NO_MUTEX
        | OpenFlags::SQLITE_OPEN_NOFOLLOW;
    if create {
        flags |= OpenFlags::SQLITE_OPEN_CREATE;
    }
    let db = Connection::open_with_flags(directory.join(filename), flags).map_err(sql_error)?;
    db.busy_timeout(Duration::from_secs(2)).map_err(sql_error)?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)
        .map_err(sql_error)?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)
        .map_err(sql_error)?;
    db.execute_batch(
        "PRAGMA trusted_schema=OFF; PRAGMA temp_store=MEMORY; PRAGMA foreign_keys=ON;",
    )
    .map_err(sql_error)?;
    Ok(db)
}

// Shared by the persistent phrase store and the on-demand, in-memory catalog.
// The caller controls token boundaries and ranking, never raw FTS expressions.
pub(super) fn create_terms(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "CREATE VIRTUAL TABLE IF NOT EXISTS doc_terms USING fts5(
        title, body, tokenize='unicode61', content='', contentless_delete=1
    );",
    )
}

pub(super) fn literal(term: &str) -> String {
    format!("\"{}\"", term.replace('"', "\"\""))
}

fn connect(directory: &Path, create: bool) -> Result<Connection, String> {
    let mut db = open_local(directory, "docs.sqlite", create)?;
    if create {
        let tx = db.transaction().map_err(sql_error)?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS documents (
                id INTEGER PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL
             ) STRICT;",
        )
        .map_err(sql_error)?;
        create_terms(&tx).map_err(sql_error)?;
        tx.commit().map_err(sql_error)?;
    }
    Ok(db)
}

// unicode61 keeps English words together but also treats consecutive Han
// characters as one word. Split Han on both sides to support even a single
// character inside a mixed-language run. Use identical rules for queries.
fn tokens(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\u{3007}'
            | '\u{3400}'..='\u{4dbf}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{f900}'..='\u{faff}'
            | '\u{20000}'..='\u{2fa1f}'
            | '\u{30000}'..='\u{3347f}' => {
                result.push(' ');
                result.push(ch);
                result.push(' ');
            }
            '\0' => result.push(' '),
            _ => result.push(ch),
        }
    }
    result
}

fn put(db: &mut Connection, id: u32, title: &str, body: &str) -> rusqlite::Result<()> {
    let terms = (tokens(title), tokens(body));
    let tx = db.transaction()?;
    tx.execute(
        "INSERT INTO documents(id, title, body) VALUES(?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET title=excluded.title, body=excluded.body",
        params![id, title, body],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO doc_terms(rowid, title, body) VALUES(?1, ?2, ?3)",
        params![id, terms.0, terms.1],
    )?;
    tx.commit()
}

// Check SQLite's borrowed bytes before UTF-8 validation and allocation, even
// for files created or modified outside this API.
fn read_text(row: &Row<'_>, column: usize, limit: usize) -> rusqlite::Result<String> {
    let value = row.get_ref(column)?;
    if matches!(value, ValueRef::Text(bytes) if bytes.len() > limit) {
        return Err(rusqlite::Error::FromSqlConversionFailure(
            column,
            value.data_type(),
            "stored document field exceeds its byte limit".into(),
        ));
    }
    Ok(value.as_str()?.to_owned())
}

fn get(db: &Connection, id: u32) -> rusqlite::Result<Option<SqliteDocument>> {
    db.query_row(
        "SELECT title, body FROM documents WHERE id=?1",
        [id],
        |row| {
            Ok(SqliteDocument {
                id,
                title: read_text(row, 0, TITLE_BYTES)?,
                body: read_text(row, 1, BODY_BYTES)?,
            })
        },
    )
    .optional()
}

fn remove(db: &mut Connection, id: u32) -> rusqlite::Result<bool> {
    let tx = db.transaction()?;
    let deleted = tx.execute("DELETE FROM documents WHERE id=?1", [id])?;
    tx.execute("DELETE FROM doc_terms WHERE rowid=?1", [id])?;
    tx.commit()?;
    Ok(deleted > 0)
}

fn search(db: &Connection, query: &str, limit: u32) -> rusqlite::Result<Vec<SqliteHit>> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }
    // Parameter binding handles SQL. Quoting separately handles FTS syntax.
    let phrase = literal(&tokens(query));
    let mut statement = db.prepare(
        "SELECT d.id, d.title, bm25(doc_terms, 5.0, 1.0) AS score
         FROM doc_terms JOIN documents d ON d.id=doc_terms.rowid
         WHERE doc_terms MATCH ?1 ORDER BY score, d.id LIMIT ?2",
    )?;
    let rows = statement.query_map(params![phrase, limit], |row| {
        Ok(SqliteHit {
            id: row.get(0)?,
            title: read_text(row, 1, TITLE_BYTES)?,
            score: row.get(2)?,
        })
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn documents_and_terms_survive_reopen_replace_and_remove() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let mut db = connect(&dir, true).unwrap();
        assert_eq!(get(&db, 0).unwrap(), None);
        let title = "Alice's \"notes\"";
        let body = "原文\n'; DROP TABLE documents; --\0继续";
        put(&mut db, 0, title, body).unwrap();
        drop(db);

        let mut db = connect(&dir, true).unwrap();
        assert_eq!(
            get(&db, 0).unwrap(),
            Some(SqliteDocument {
                id: 0,
                title: title.into(),
                body: body.into()
            })
        );
        assert_eq!(search(&db, "继续", 10).unwrap()[0].id, 0);
        put(&mut db, 0, "Updated", "全文检索").unwrap();
        assert_eq!(get(&db, 0).unwrap().unwrap().body, "全文检索");
        assert!(search(&db, "notes", 10).unwrap().is_empty());
        assert_eq!(search(&db, "检索", 10).unwrap()[0].title, "Updated");
        assert!(remove(&mut db, 0).unwrap());
        assert!(!remove(&mut db, 0).unwrap());
        drop(db);

        let db = connect(&dir, false).unwrap();
        assert_eq!(get(&db, 0).unwrap(), None);
        assert!(search(&db, "检索", 10).unwrap().is_empty());
    }

    #[test]
    fn short_han_phrases_and_english_words_are_literal_and_ranked() {
        let tmp = tempdir().unwrap();
        let mut db = connect(&tmp.path().canonicalize().unwrap(), true).unwrap();
        for id in [7, 2] {
            put(&mut db, id, "Other", "使用SQLite全文检索").unwrap();
        }
        put(&mut db, u32::MAX, "使用SQLite全文检索", "Other").unwrap();
        for query in ["索", "检索", "sqlite", "SQLite全文", "全文检索"] {
            let hits = search(&db, query, 3).unwrap();
            assert_eq!(hits.len(), 3);
            let SqliteHit { id, title, score } = &hits[0];
            assert_eq!(*id, u32::MAX);
            assert_eq!(title, "使用SQLite全文检索");
            assert!(*score < hits[1].score);
            assert_eq!(hits[1].id, 2);
            assert_eq!(hits[2].id, 7);
            assert_eq!(search(&db, query, 1).unwrap().as_slice(), &hits[..1]);
        }
        for query in [
            "",
            "  ",
            "!!!",
            "索检",
            "sql",
            "检索\" OR \"Other",
            "title:Other",
            "*",
        ] {
            assert!(search(&db, query, 10).unwrap().is_empty(), "{query:?}");
        }
    }

    #[test]
    fn failed_index_mutation_rolls_back_the_document_change() {
        let tmp = tempdir().unwrap();
        let mut db = connect(&tmp.path().canonicalize().unwrap(), true).unwrap();
        put(&mut db, 42, "old", "body").unwrap();
        db.execute_batch("ALTER TABLE doc_terms RENAME TO offline_terms")
            .unwrap();
        assert!(put(&mut db, 42, "new", "body").is_err());
        assert!(remove(&mut db, 42).is_err());
        assert_eq!(get(&db, 42).unwrap().unwrap().title, "old");
        db.execute_batch("ALTER TABLE offline_terms RENAME TO doc_terms")
            .unwrap();
        assert_eq!(search(&db, "old", 1).unwrap()[0].id, 42);
    }

    #[test]
    fn request_limits_use_utf8_bytes_and_bound_hit_count() {
        assert!(validate_document(&"a".repeat(TITLE_BYTES), &"b".repeat(BODY_BYTES)).is_ok());
        assert!(validate_document(&"文".repeat(TITLE_BYTES / 3 + 1), "").is_err());
        assert!(validate_document("", &"b".repeat(BODY_BYTES + 1)).is_err());
        assert!(validate_query(&"a".repeat(QUERY_BYTES), MAX_RESULTS).is_ok());
        assert!(validate_query(&"a".repeat(QUERY_BYTES + 1), 1).is_err());
        assert!(validate_query("a\0b", 1).is_err());
        assert!(validate_query("a", 0).is_err());
        assert!(validate_query("a", MAX_RESULTS + 1).is_err());
    }

    #[test]
    fn stored_text_must_fit_the_same_limits_on_read() {
        let tmp = tempdir().unwrap();
        let mut db = connect(&tmp.path().canonicalize().unwrap(), true).unwrap();
        put(&mut db, 1, "Notes", "查找").unwrap();
        db.execute(
            "UPDATE documents SET title=?1",
            ["文".repeat(TITLE_BYTES / 3 + 1)],
        )
        .unwrap();
        assert!(get(&db, 1).is_err());
        assert!(search(&db, "查找", 1).is_err());
        db.execute(
            "UPDATE documents SET title=?1, body=?2",
            params!["a".repeat(TITLE_BYTES), "b".repeat(BODY_BYTES + 1)],
        )
        .unwrap();
        assert!(get(&db, 1).is_err());
        assert_eq!(search(&db, "查找", 1).unwrap()[0].title.len(), TITLE_BYTES);
        db.execute("UPDATE documents SET body=?1", ["b".repeat(BODY_BYTES)])
            .unwrap();
        assert_eq!(get(&db, 1).unwrap().unwrap().body.len(), BODY_BYTES);
    }

    #[test]
    fn missing_invalid_and_linked_database_files_are_rejected() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        assert!(connect(&dir, false).is_err());
        let outside = tempdir().unwrap();
        let target = outside.path().join("other");
        std::fs::write(&target, b"external data").unwrap();
        for name in [
            "docs.sqlite",
            "docs.sqlite-journal",
            "docs.sqlite-wal",
            "docs.sqlite-shm",
        ] {
            let path = dir.join(name);
            std::fs::hard_link(&target, &path).unwrap();
            assert!(connect(&dir, true).is_err());
            std::fs::remove_file(&path).unwrap();
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink(&target, &path).unwrap();
                assert!(connect(&dir, true).is_err());
                std::fs::remove_file(&path).unwrap();
            }
        }
        assert_eq!(std::fs::read(&target).unwrap(), b"external data");
        std::fs::write(dir.join("docs.sqlite"), b"invalid sqlite file").unwrap();
        assert!(connect(&dir, true).is_err());
    }

    #[test]
    fn async_api_observes_grants_and_disposal() {
        use super::super::granted;
        let tmp = tempdir().unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        runtime.block_on(async {
            let mut denied = granted(tmp.path());
            std::sync::Arc::make_mut(&mut denied.access)
                .declared
                .fs
                .write
                .clear();
            assert!(SqliteStore::open(denied, "notes".into()).await.is_err());
            assert_eq!(tmp.path().read_dir().unwrap().count(), 0);

            let open = || SqliteStore::open(granted(tmp.path()), "notes".into());
            let store = Instance::new(open().await.unwrap());
            SqliteStore::put(store.clone(), 1, "Notes".into(), "搜索".into())
                .await
                .unwrap();
            let pending = SqliteStore::get(store.clone(), 1);
            store.dispose();
            assert!(pending.await.unwrap_err().contains("disposed"));

            let reopened = Instance::new(open().await.unwrap());
            let hits = SqliteStore::search(reopened.clone(), "搜".into(), 1)
                .await
                .unwrap();
            assert_eq!(hits[0].id, 1);
            assert!(SqliteStore::remove(reopened.clone(), 1).await.unwrap());
            assert_eq!(SqliteStore::get(reopened, 1).await.unwrap(), None);
        });
    }
}
