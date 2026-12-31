use super::{
    features,
    model::*,
    objects,
    search::Query,
    service::{Engine, Service},
    store::Catalog,
};
use crate::storage::{StorePath, environment::env_key, granted, sdr::Sdr};
use anyhow::Result;
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use serde_json::json;
use std::{fs, io::Cursor, path::Path, time::Duration};
use tempfile::tempdir;

fn input(title: &str, body: &str) -> CatalogInput {
    CatalogInput {
        title: title.into(),
        body: Some(body.into()),
        attributes: json!({"source":"note"}),
        slugs: vec![],
        files: vec![],
    }
}

fn open(parent: &Path) -> Result<Engine> {
    Ok(Engine::new(
        Catalog::open(parent)?,
        Duration::from_secs(120),
    ))
}

fn query(engine: &mut Engine, q: &str, mode: &str) -> Result<CatalogHits> {
    engine.search(
        Query::Text {
            text: q.into(),
            mode: mode.into(),
            projection: None,
        },
        100,
    )
}

fn staged(title: &str, body: &str, stage: &Path, rgb: [u8; 3]) -> Result<CatalogInput> {
    let mut row = input(title, body);
    let image = DynamicImage::ImageRgb8(RgbImage::from_pixel(120, 300, Rgb(rgb)));
    let mut buf = Cursor::new(vec![]);
    image.write_to(&mut buf, ImageFormat::WebP)?;
    fs::write(stage.join("asset-photo.webp"), buf.into_inner())?;
    fs::write(stage.join("asset-source.html"), "shared original")?;
    row.files = vec![
        Attachment {
            role: "photo".into(),
            format: "webp".into(),
        },
        Attachment {
            role: "source".into(),
            format: "html".into(),
        },
    ];
    Ok(row)
}

#[test]
fn text_is_literal_cjk_aware_lazy_incremental_and_rebuildable() -> Result<()> {
    let root = tempdir()?;
    let mut e = open(root.path())?;
    let a = e.store.insert(input("文库", "全文检索 和 SQLite"), None)?;
    let b = e.store.insert(input("另一本书", "索检 Rust"), None)?;
    assert!(!e.info().warm);
    assert!(!e.store.root.join("derived-postings").exists());
    let first = query(&mut e, "检索", "text")?;
    assert_eq!(first.ids, [a]);
    assert_eq!((first.full_text_changes, first.posting_changes), (2, 2));
    assert_eq!(query(&mut e, "索检", "text")?.ids, [b]);
    assert_eq!(query(&mut e, "检", "text")?.ids.len(), 2);
    assert_eq!(query(&mut e, "\"RUST\" + () *", "text")?.ids, [b]);
    assert!(query(&mut e, "\"***", "text")?.ids.is_empty());
    assert_eq!(query(&mut e, "sqlite", "text")?.posting_changes, 0);
    e.store.retag(
        a,
        vec![" dev / rust / lmdb ".into(), "dev/rust/lmdb".into()],
        "user",
        "me",
    )?;
    assert_eq!(e.store.get(a, 0)?.entry.slugs, ["dev/rust/lmdb"]);
    assert!(
        e.store
            .retag(a, vec!["../invalid".into()], "user", "me")
            .is_err()
    );
    let updated = query(&mut e, "lmdb", "text")?;
    assert_eq!(
        (
            updated.full_text_changes,
            updated.posting_changes,
            updated.ids
        ),
        (1, 1, vec![a])
    );
    assert_eq!(e.store.list(0, 1)?.items[0].id, b);
    assert_eq!(e.store.list(b, 1)?.items[0].id, a);
    assert!(e.store.remove(a)?);
    assert!(!e.store.remove(a)?);
    assert_eq!(e.store.list(0, 10)?.rev, 4.);
    drop(e);
    let mut e = open(root.path())?;
    let reopened = query(&mut e, "检索", "text")?;
    assert!(reopened.ids.is_empty());
    assert_eq!(
        (reopened.full_text_changes, reopened.posting_changes),
        (2, 1)
    );
    assert!(query(&mut e, "lmdb", "text")?.ids.is_empty());
    e.reset()?;
    assert!(!e.info().warm);
    assert!(!e.store.root.join("derived-postings/data.mdb").exists());
    let reset = query(&mut e, "rust", "text")?;
    assert_eq!((reset.ids, reset.posting_changes), (vec![b], 2));
    for entry in fs::read_dir(&e.store.root)? {
        assert!(!entry?.file_name().to_string_lossy().contains("fts"));
    }
    Ok(())
}

#[test]
fn namespace_space_width_and_version_are_independent_across_reopen() -> Result<()> {
    let root = tempdir()?;
    let dir = |name: &str| {
        StorePath::new(granted(root.path()), name.into())
            .unwrap()
            .directory()
            .unwrap()
    };
    let mut a = open(&dir("one"))?;
    assert!(open(&dir("one")).is_err());
    let mut b = open(&dir("two"))?;
    let first = a.store.insert(input("one", ""), None)?;
    let second = a.store.insert(input("two", ""), None)?;
    let other = b.store.insert(input("other", ""), None)?;
    let code = Sdr::from_bits(256, vec![1, 3, 9]).unwrap();
    let wide = Sdr::from_bits(512, vec![1, 3, 9]).unwrap();
    a.store.assign(first, "topic", 1, &code)?;
    a.store.assign(second, "topic", 2, &code)?;
    a.store.assign(second, "topic", 1, &wide)?;
    a.store.assign(second, "motion", 1, &code)?;
    b.store
        .assign(other, "topic", 1, &Sdr::from_bits(256, vec![77]).unwrap())?;
    let hits = |e: &mut Engine, space: &str, version: u32, width: u32| -> Result<Vec<u32>> {
        let slot = e.store.slot(space, version, width)?.unwrap();
        Ok(e.search(
            Query::Sparse {
                slot,
                bits: code.bits.clone(),
            },
            32,
        )?
        .ids)
    };
    assert_eq!(hits(&mut a, "topic", 1, 256)?, [first]);
    assert_eq!(hits(&mut a, "topic", 2, 256)?, [second]);
    assert_eq!(hits(&mut a, "topic", 1, 512)?, [second]);
    assert_eq!(hits(&mut a, "motion", 1, 256)?, [second]);
    assert!(hits(&mut b, "topic", 1, 256)?.is_empty());
    assert!(a.store.assign(second, "host.lexical", 1, &code).is_err());
    drop(a);
    let mut a = open(&dir("one"))?;
    assert_eq!(hits(&mut a, "topic", 1, 256)?, [first]);
    a.store
        .assign(first, "topic", 1, &Sdr::from_bits(256, vec![]).unwrap())?;
    assert!(hits(&mut a, "topic", 1, 256)?.is_empty());
    a.store.remove(second)?;
    assert!(hits(&mut a, "motion", 1, 256)?.is_empty());
    Ok(())
}

#[test]
fn recommendations_do_not_write_and_manual_edges_are_directional() -> Result<()> {
    let root = tempdir()?;
    let mut e = open(root.path())?;
    let a = e.store.insert(input("One", "orange sqlite"), None)?;
    let b = e.store.insert(input("Two", "sqlite fruit"), None)?;
    let c = e.store.insert(input("Three", "mountain"), None)?;
    assert_eq!(e.search(Query::Similar(a), 10)?.ids, [b]);
    assert!(e.store.edges(b, 0, 100)?.is_empty());
    assert_eq!(e.store.list(0, 10)?.rev, 3.);
    assert!(
        e.store
            .set_edge(a, a, "ref", Some(""), "manual", "reader")
            .is_err()
    );
    e.store
        .set_edge(a, b, "ref", Some("read me"), "manual", "reader")?;
    e.store
        .set_edge(b, a, "ref", Some("other direction"), "manual", "second")?;
    e.store
        .set_edge(a, c, "see", Some("note"), "imported", "who")?;
    e.store
        .set_edge(a, b, "ref", Some("updated"), "manual", "editor")?;
    let links = e.store.edges(b, 0, 100)?;
    assert_eq!(links.len(), 2);
    assert_eq!(e.store.edges(b, 1, 1)?[0].src_id, b);
    assert!(e.store.edges(b, 0, 101).is_err());
    assert_eq!((links[0].src_id, links[0].dst_id), (a, b));
    assert_eq!((&*links[0].note, &*links[0].actor), ("updated", "editor"));
    assert_eq!(e.store.get(a, 0)?.body.as_deref(), Some("orange sqlite"));
    e.store.set_edge(a, b, "ref", None, "manual", "me")?;
    assert_eq!(e.store.edges(b, 0, 100)?[0].src_id, b);
    assert_eq!(e.store.edges(a, 0, 100)?.len(), 2);
    e.store.remove(a)?;
    assert!(e.store.edges(b, 0, 100)?.is_empty() && e.store.edges(c, 0, 100)?.is_empty());
    assert!(
        e.store
            .set_edge(b, a, "ref", Some(""), "manual", "reader")
            .is_err()
    );
    Ok(())
}

#[test]
fn same_text_distinct_pixels_semantics_and_no_photo() -> Result<()> {
    let root = tempdir()?;
    let stage = tempdir()?;
    let mut e = open(root.path())?;
    let a = e.store.insert(
        staged("a", "identical", stage.path(), [250, 0, 0])?,
        Some(stage.path()),
    )?;
    let b = e.store.insert(
        staged("b", "identical", stage.path(), [0, 0, 250])?,
        Some(stage.path()),
    )?;
    let c = e.store.insert(input("红色", "identical"), None)?;
    assert_eq!(query(&mut e, "红色", "image")?.ids, [a]);
    assert_eq!(query(&mut e, "blue", "image")?.ids, [b]);
    assert_eq!(query(&mut e, "红色", "text")?.ids, [c]);
    assert_eq!(query(&mut e, "红色", "hybrid")?.ids, [a, c]);
    assert!(query(&mut e, "identical", "image")?.ids.is_empty());
    let vector = vec![0.2; 512];
    e.store.patch(
        b,
        Patch {
            embedding: Some(vector.clone()),
            ..Patch::default()
        },
        || Ok(()),
    )?;
    assert!(
        e.store
            .patch(
                c,
                Patch {
                    embedding: Some(vector.clone()),
                    ..Patch::default()
                },
                || Ok(()),
            )
            .is_err()
    );
    let semantic = |text: &str| Query::Text {
        text: text.into(),
        mode: "image".into(),
        projection: Some(Ok(features::project(&vector).unwrap())),
    };
    assert_eq!(e.search(semantic("a train"), 10)?.ids, [b]);
    assert_eq!(e.search(semantic("a red train"), 10)?.ids, [a]);
    assert!(features::project(&[0.; 512]).is_err());
    let entry = e.store.get(a, 0)?.entry;
    let photo = &entry.files[0];
    assert_eq!(photo.hash.len(), 64);
    assert_eq!((photo.width, photo.height), (Some(120), Some(300)));
    assert_eq!(entry.files[1].hash, e.store.get(b, 0)?.entry.files[1].hash);
    e.store.remove(a)?;
    assert!(!Path::new(&photo.path).exists());
    assert!(Path::new(&entry.files[1].path).exists());
    e.store.remove(b)?;
    assert!(!Path::new(&entry.files[1].path).exists());
    Ok(())
}

#[test]
fn cold_backup_with_matching_id_and_revision_but_divergent_history() -> Result<()> {
    let root = tempdir()?;
    let mut e = open(root.path())?;
    let a = e.store.insert(input("a", "alpha"), None)?;
    let path = e.store.root.join("catalog.sqlite");
    drop(e);
    let backup = fs::read(&path)?;
    let mut e = open(root.path())?;
    e.store.retag(a, vec!["wrong".into()], "manual", "local")?;
    assert_eq!(query(&mut e, "wrong", "text")?.posting_changes, 1);
    drop(e);
    fs::write(&path, backup)?;
    let mut e = open(root.path())?;
    e.store.retag(a, vec!["right".into()], "manual", "local")?;
    let hit = query(&mut e, "right", "text")?;
    assert_eq!((hit.rev, hit.posting_changes, hit.ids), (2., 1, vec![a]));
    assert!(query(&mut e, "wrong", "text")?.ids.is_empty());
    Ok(())
}

#[test]
fn integrity_guard_and_unicode_pages() -> Result<()> {
    let root = tempdir()?;
    let mut e = open(root.path())?;
    let a = e
        .store
        .insert(input("a", &format!("{}结尾", "😀".repeat(12000))), None)?;
    assert_eq!(e.store.get(a, 1)?.body.as_deref(), Some("结尾"));
    assert!(e.store.get(a, 2).is_err());
    let marker = e.store.root.join("library.id");
    let cas = objects::Objects::open(&e.store.root)?;
    assert!(cas.path("../elsewhere").is_err());
    let name = cas.put(b"orphan", "html")?;
    let path = cas.path(&name)?;
    fs::write(&path, b"tampered")?;
    assert!(cas.read(&name).is_err());
    drop(e);
    fs::write(marker, "different library")?;
    assert!(open(root.path()).is_err());
    assert!(path.exists());
    Ok(())
}

#[test]
fn ttl_drops_the_real_mapping_even_when_status_is_polled() -> Result<()> {
    let root = tempdir()?;
    let service = Service::open(root.path(), Duration::from_millis(125))?;
    let rt = tokio::runtime::Builder::new_current_thread().build()?;
    rt.block_on(async {
        let caller = std::thread::current().id();
        let worker = service
            .call(move |e| {
                e.store.insert(input("title", "text"), None)?;
                Ok(std::thread::current().id())
            })
            .await
            .unwrap();
        assert_ne!(worker, caller);
        assert!(!service.call(|e| Ok(e.info().warm)).await.unwrap());
        let first = service.call(|e| query(e, "text", "text")).await.unwrap();
        assert_eq!(first.posting_changes, 1);
        let key = env_key(&root.path().join("catalog/derived-postings")).unwrap();
        assert!(heed::env_closing_event(&key).is_some());
        let start = std::time::Instant::now();
        while service.call(|e| Ok(e.info().warm)).await.unwrap() {
            assert!(start.elapsed() < Duration::from_secs(4));
            std::thread::sleep(Duration::from_millis(30));
        }
        assert!(heed::env_closing_event(&key).is_none());
        let reopened = service.call(|e| query(e, "text", "text")).await.unwrap();
        assert_eq!(
            (reopened.posting_changes, reopened.full_text_changes),
            (0, 1)
        );
        service.call(|e| e.reset()).await.unwrap();
    });
    Ok(())
}

#[test]
fn dense_codes_flush_inside_one_transaction_and_space_limits_are_atomic() -> Result<()> {
    let root = tempdir()?;
    let mut e = open(root.path())?;
    let id = e.store.insert(input("one", "body"), None)?;
    let dense = Sdr::from_bits(65536, (0..65536).collect()).unwrap();
    let one = Sdr::from_bits(65536, vec![65535]).unwrap();
    e.store.assign(id, "dense", 1, &dense)?;
    assert!(e.store.assign(id, "overflow", 1, &one).is_err());
    assert!(e.store.slot("overflow", 1, 65536)?.is_none());
    let slot = e.store.slot("dense", 1, 65536)?.unwrap();
    let q = || Query::Sparse {
        slot,
        bits: one.bits.clone(),
    };
    assert_eq!(e.search(q(), 10)?.ids, [id]);
    e.store
        .assign(id, "dense", 1, &Sdr::from_bits(65536, vec![]).unwrap())?;
    assert!(e.search(q(), 10)?.ids.is_empty());
    for version in 1..=32 {
        e.store.assign(id, "test", version, &one)?;
    }
    let rev = e.store.list(0, 10)?.rev;
    assert!(e.store.assign(id, "test", 33, &one).is_err());
    assert_eq!(e.store.list(0, 10)?.rev, rev);
    e.store
        .assign(id, "test", 1, &Sdr::from_bits(65536, vec![]).unwrap())?;
    e.store.assign(id, "test", 33, &one)?;
    Ok(())
}

#[test]
fn staged_objects_cannot_shadow_control_files() -> Result<()> {
    let root = tempdir()?;
    let from = tempdir()?;
    let into = tempdir()?;
    let mut e = open(root.path())?;
    let mut value = input("JSON", "notes");
    for role in ["request", "response", "con"] {
        let f = Attachment {
            role: role.into(),
            format: "json".into(),
        };
        fs::write(from.path().join(f.filename()?), role)?;
        value.files.push(f);
    }
    let id = e.store.insert(value, Some(from.path()))?;
    fs::write(into.path().join("request.json"), "control")?;
    let mapping = e.store.stage(
        id,
        into.path(),
        &["request".into(), "response".into(), "con".into()],
    )?;
    for role in ["request", "response", "con"] {
        let file = mapping[role].as_str().unwrap();
        assert_eq!(fs::read_to_string(into.path().join(file))?, role);
    }
    assert_eq!(
        fs::read_to_string(into.path().join("request.json"))?,
        "control"
    );
    assert!(
        Attachment {
            role: "Request".into(),
            format: "json".into()
        }
        .filename()
        .is_err()
    );
    Ok(())
}

#[test]
fn cancel_during_ingest_or_patch_rolls_back_revision_and_content() -> Result<()> {
    let root = tempdir()?;
    let src = tempdir()?;
    let mut e = open(root.path())?;
    let item = staged("cancelled", "body", src.path(), [9, 9, 9])?;
    let checks = std::cell::Cell::new(0);
    let before = e.store.list(0, 10)?.rev;
    let result = e.store.insert_checked(item, Some(src.path()), || {
        checks.set(checks.get() + 1);
        anyhow::ensure!(checks.get() <= 2, "cancelled at commit");
        Ok(())
    });
    assert_eq!(result.unwrap_err().to_string(), "cancelled at commit");
    assert_eq!(e.store.list(0, 10)?.rev, before);
    assert!(e.store.list(0, 10)?.items.is_empty());
    let id = e.store.insert(input("kept", "old body"), None)?;
    let before = e.store.list(0, 10)?.rev;
    assert!(
        e.store
            .patch(
                id,
                Patch {
                    body: Some("new body".into()),
                    ..Patch::default()
                },
                || anyhow::bail!("cancelled")
            )
            .is_err()
    );
    assert_eq!(e.store.list(0, 10)?.rev, before);
    assert_eq!(e.store.get(id, 0)?.body.as_deref(), Some("old body"));
    Ok(())
}

#[test]
fn stage_only_verified_requested_inputs_despite_unrelated_corruption() -> Result<()> {
    let root = tempdir()?;
    let from = tempdir()?;
    let into = tempdir()?;
    let mut e = open(root.path())?;
    let mut row = staged("title", "body", from.path(), [0, 0, 90])?;
    for (role, ext) in [("dom", "html"), ("mhtml", "mhtml")] {
        let file = Attachment {
            role: role.into(),
            format: ext.into(),
        };
        fs::write(from.path().join(file.filename()?), role)?;
        row.files.push(file);
    }
    let id = e.store.insert(row, Some(from.path()))?;
    for f in e.store.get(id, 0)?.entry.files {
        if f.role == "mhtml" {
            fs::remove_file(f.path)?;
        } else if f.role == "photo" {
            fs::write(f.path, "corrupt")?;
        }
    }
    for roles in [vec!["dom".into()], vec!["dom".into(), "photo".into()]] {
        assert_eq!(
            e.store.stage(id, into.path(), &roles)?,
            json!({"dom":"asset-dom.html"})
        );
        assert_eq!(fs::read(into.path().join("asset-dom.html"))?, b"dom");
        assert_eq!(fs::read_dir(into.path())?.count(), 1);
    }
    Ok(())
}
