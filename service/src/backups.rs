//! Backups of the whole database, and getting a landscape back as it was at any moment. That's something else than going back to a
//! version: it's for whoever runs the server, and works if nobody kept one.

use crate::error::{Error, Result};
use crate::store::{Store, project_at};
use excalidraw_rs::architecture::{Id, Project};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use std::path::{Path, PathBuf};

/// How many are kept of those that are made each day.
pub const KEPT: usize = 14;

fn day(now: i64) -> String {
    chrono::DateTime::from_timestamp_millis(now).unwrap_or_default().format("%Y-%m-%d-%H%M%S").to_string()
}

/// Writes a copy that's whole, while the server goes on.
pub fn write(store: &Store, to: &Path) -> Result<()> {
    if to.exists() {
        return Err(Error::Conflict(format!("{} is there already", to.display())));
    }
    let half = to.with_extension("half");
    let _ = std::fs::remove_file(&half);
    {
        let db = store.db();
        db.backup("main", &half, None::<fn(rusqlite::backup::Progress)>)?;
        drop(db);
        // so that it's one file, whatever is done with it
        let copy = Connection::open(&half)?;
        copy.pragma_update(None, "journal_mode", "DELETE")?;
        crate::store::renamed(&copy, true)?;
    }
    check(&half)?;
    std::fs::rename(&half, to)?;
    Ok(())
}

/// Whether a file is a database that's whole.
pub fn check(file: &Path) -> Result<()> {
    let db = open(file)?;
    let fine: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    if fine == "ok" { Ok(()) } else { Err(Error::Broken(format!("{} is damaged: {fine}", file.display()))) }
}

fn open(file: &Path) -> Result<Connection> {
    // it's only read, whatever happens
    Ok(Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?)
}

/// Whether it's time for another one. That goes by those that are there, as the server may have been started again since.
pub fn is_due(dir: &Path, now: i64) -> bool {
    let last = made(dir).pop().and_then(|p| Some(p.file_stem()?.to_str()?.strip_prefix("excalipanel-")?.to_string()));
    let last = last.and_then(|d| chrono::NaiveDateTime::parse_from_str(&d, "%Y-%m-%d-%H%M%S").ok()).map(|d| d.and_utc().timestamp_millis());
    // one from the future is of a clock that was wrong
    last.is_none_or(|l| now - l >= DAY || l > now + DAY)
}

const DAY: i64 = 24 * 60 * 60 * 1000;

/// Those that were made each day, the oldest first.
fn made(dir: &Path) -> Vec<PathBuf> {
    let Ok(all) = std::fs::read_dir(dir) else { return vec![] };
    let mut all: Vec<PathBuf> = all.flatten().map(|f| f.path()).filter(|p| {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        name.starts_with("excalipanel-") && name.ends_with(".db")
    }).collect();
    all.sort();
    all
}

/// Makes one into a folder, and deletes the oldest of those made like this.
pub fn keep(store: &Store, dir: &Path, now: i64, most: usize) -> Result<PathBuf> {
    excalidraw_rs::app::private_dir(dir)?;
    let to = dir.join(format!("excalipanel-{}.db", day(now)));
    write(store, &to)?;
    let mut all = made(dir);
    let old = all.len().saturating_sub(most);
    for p in all.drain(..old) {
        std::fs::remove_file(p)?;
    }
    Ok(to)
}

/// A landscape as it was at a moment, with its images, out of a backup or of the database that's in use. Neither is changed.
pub fn as_it_was(file: &Path, landscape: &str, time: i64) -> Result<(Project, u64)> {
    let db = open(file)?;
    let at: Option<i64> = db.query_row("SELECT max(seq) FROM changes WHERE landscape = ? AND time <= ?", params![landscape, time], |r| r.get(0)).optional()?.flatten();
    let begun: Option<i64> = db.query_row("SELECT created FROM landscapes WHERE id = ?", [landscape], |r| r.get(0)).optional()?;
    if begun.ok_or(Error::NotFound)? > time {
        return Err(Error::NotFound);
    }
    let (mut p, seq) = project_at(&db, landscape, Some(at.unwrap_or(0) as u64))?;
    let ids: std::collections::BTreeSet<Id> = std::iter::once(&p.model).chain(p.versions.iter().map(|v| &*v.model)).chain(p.drafts.iter().flat_map(|d| [&*d.base, &d.model])).flat_map(crate::hub::images_of).collect();
    for id in ids {
        let found = db.query_row("SELECT mime, bytes FROM images WHERE landscape = ? AND id = ?", params![landscape, id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))).optional()?;
        let (mime, bytes) = found.ok_or_else(|| Error::Broken(format!("the image {id} isn't in {}", file.display())))?;
        let mut f = excalidraw_rs::model::FileData::from_bytes(&mime, &bytes);
        f.id = id.clone();
        p.files.insert(id, std::sync::Arc::new(f));
    }
    Ok((p, seq))
}

/// Its id, organization and name, since when it's there, when it was changed, and whether it was deleted.
pub type Listed = (Id, String, String, i64, i64, bool);

/// The landscapes in a file, for finding the one that's meant.
pub fn list(file: &Path) -> Result<Vec<Listed>> {
    let db = open(file)?;
    let mut q = db.prepare("SELECT l.id, o.name, l.name, l.created, l.changed, l.deleted IS NOT NULL FROM landscapes l JOIN organizations o ON o.id = l.organization ORDER BY o.name, l.name")?;
    let rows = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
