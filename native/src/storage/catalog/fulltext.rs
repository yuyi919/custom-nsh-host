//! Share SQLite's FTS5 engine with SqliteStore but keep this projection ephemeral.
use super::{
    model::{Change, Id, Revision},
    terms::tokenize,
};
use crate::storage::sqlite::{create_terms, literal};
use anyhow::Result;
use rusqlite::{Connection, params};
use std::collections::BTreeSet;

pub(super) struct FullText {
    db: Connection,
    pub rev: Revision,
}

impl FullText {
    pub fn empty() -> Result<Self> {
        let db = Connection::open_in_memory()?;
        db.execute_batch("PRAGMA temp_store=MEMORY;")?;
        create_terms(&db)?;
        Ok(Self { db, rev: 0 })
    }

    pub fn apply(&mut self, changes: &[Change]) -> Result<u32> {
        let pending = &changes[changes.partition_point(|c| c.rev <= self.rev)..];
        let Some(last) = pending.last() else {
            return Ok(0);
        };
        let tx = self.db.transaction()?;
        for change in pending {
            if let Some(doc) = &change.document {
                let mut title = String::new();
                let mut body = String::new();
                let append = |out: &mut String, value: &str| {
                    tokenize(value, false, |word| {
                        out.push_str(word);
                        out.push(' ');
                    })
                };
                append(&mut title, &doc.title);
                for tag in &doc.slugs {
                    append(&mut title, tag);
                }
                append(&mut body, &doc.body);
                tx.execute(
                    "INSERT OR REPLACE INTO doc_terms(rowid,title,body) VALUES(?1,?2,?3)",
                    params![change.id, title, body],
                )?;
            } else {
                tx.execute("DELETE FROM doc_terms WHERE rowid=?1", [change.id])?;
            }
        }
        tx.commit()?;
        self.rev = last.rev;
        Ok(pending.len() as u32)
    }

    pub fn rank(&self, text: &str, limit: usize) -> Result<Vec<Id>> {
        let mut terms = BTreeSet::new();
        tokenize(text, true, |word| {
            terms.insert(literal(word));
        });
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let expr = terms.into_iter().collect::<Vec<_>>().join(" OR ");
        let mut stmt=self.db.prepare_cached(
            "SELECT rowid FROM doc_terms WHERE doc_terms MATCH ?1 ORDER BY bm25(doc_terms,5.0,1.0),rowid LIMIT ?2")?;
        Ok(stmt
            .query_map(params![expr, limit as u32], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }
}
