use super::terms::tokenize;
use crate::catalog::{Change, Revision};
use crate::model::Id;
use anyhow::{Context, Result};
use std::collections::BTreeSet;
use tantivy::{
    Index, IndexReader, IndexWriter, ReloadPolicy, TantivyDocument, Term,
    collector::TopDocs,
    doc,
    query::{BooleanQuery, Query, TermQuery},
    schema::{
        Field, INDEXED, IndexRecordOption, STORED, Schema, TextFieldIndexing, TextOptions, Value,
    },
};

pub(super) struct FullText {
    writer: IndexWriter,
    reader: IndexReader,
    key: Field,
    body: Field,
    pub rev: Revision,
}

impl FullText {
    pub fn empty() -> Result<Self> {
        let mut schema = Schema::builder();
        let key = schema.add_u64_field("bookmark", INDEXED | STORED);
        let body = schema.add_text_field(
            "body",
            TextOptions::default().set_indexing_options(
                TextFieldIndexing::default()
                    .set_tokenizer("whitespace")
                    .set_index_option(IndexRecordOption::WithFreqs),
            ),
        );
        let index = Index::create_in_ram(schema.build());
        let writer = index.writer_with_num_threads(1, 20_000_000)?;
        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()?;
        Ok(Self {
            writer,
            reader,
            key,
            body,
            rev: 0,
        })
    }

    pub fn apply(&mut self, changes: &[Change]) -> Result<usize> {
        let mut count = 0;
        for row in changes {
            if row.rev <= self.rev {
                continue;
            }
            if self.rev != 0 {
                self.writer
                    .delete_term(Term::from_field_u64(self.key, row.id.into()));
            }
            if let Some(doc) = &row.document {
                let mut body = String::new();
                for section in std::iter::once(&doc.title)
                    .chain(&doc.slugs)
                    .chain([&doc.body])
                {
                    tokenize(section, false, |word| {
                        body.push_str(word);
                        body.push(' ');
                    });
                }
                self.writer
                    .add_document(doc!(self.key=>u64::from(row.id),self.body=>body))?;
            }
            count += 1;
        }
        if count > 0 {
            self.writer.commit()?;
            self.reader.reload()?;
            self.rev = changes.last().unwrap().rev;
        }
        Ok(count)
    }

    pub fn rank(&self, text: &str, limit: usize) -> Result<Vec<Id>> {
        let mut keywords = BTreeSet::new();
        tokenize(text, true, |s| {
            keywords.insert(s.to_owned());
        });
        if keywords.is_empty() {
            return Ok(vec![]);
        }
        // Construct terms directly. A pasted URL is never parsed as query syntax.
        let parts = keywords
            .into_iter()
            .map(|word| {
                Box::new(TermQuery::new(
                    Term::from_field_text(self.body, &word),
                    IndexRecordOption::WithFreqs,
                )) as Box<dyn Query>
            })
            .collect();
        let searcher = self.reader.searcher();
        let hits = searcher.search(
            &BooleanQuery::union(parts),
            &TopDocs::with_limit(limit).order_by_score(),
        )?;
        let mut ids = Vec::with_capacity(hits.len());
        for (score, address) in hits {
            let doc: TantivyDocument = searcher.doc(address)?;
            let id = doc
                .get_first(self.key)
                .and_then(|v| v.as_u64())
                .context("索引缺少文档 ID")?;
            ids.push((score, Id::try_from(id)?));
        }
        ids.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        Ok(ids.into_iter().map(|(_, id)| id).collect())
    }
}
