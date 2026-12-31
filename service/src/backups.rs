//! Backups of the whole database, and getting a landscape back as it was at any moment. That's something else than going back to a
//! version: it's for whoever runs the server, and works if nobody kept one.

use crate::crypt::{self, KeyService};
use crate::error::{Error, Result};
use crate::sql::{Connection, OptionalExtension, params};
use crate::store::{Store, connect, project_at};
use excalidraw_rs::architecture::{Id, Project};
use std::path::{Path, PathBuf};

/// How many are kept of those that are made each day.
pub const KEPT: usize = 14;

pub(crate) fn day(now: i64) -> String {
    chrono::DateTime::from_timestamp_millis(now).unwrap_or_default().format("%Y-%m-%d-%H%M%S").to_string()
}

/// Writes a copy that's whole, while the server goes on.
pub fn write(store: &Store, to: &Path) -> Result<()> {
    if to.exists() {
        return Err(Error::Conflict(format!("{} is there already", to.display())));
    }
    let half = to.with_extension("half");
    let _ = std::fs::remove_file(&half);
    let key = store.key();
    if store.is_locked() {
        return Err(Error::Broken("the key of the data can't be had, so there's nothing to write".into()));
    }
    if let Some(at) = store.postgres() {
        crate::moving::into_file(at, &half, key.as_ref())?;
    }
    {
        // encrypted with the same key, if there's one
        let mut copy = connect(&half, key.as_ref(), false)?;
        if store.postgres().is_none() {
            let db = store.db();
            rusqlite::backup::Backup::new(db.file()?, copy.file_mut()?)?.run_to_completion(1000, std::time::Duration::ZERO, None)?;
        }
        // so that it's one file, whatever is done with it
        copy.file()?.pragma_update(None, "journal_mode", "DELETE")?;
        crate::store::renamed(&copy, true)?;
    }
    whole(&connect(&half, key.as_ref(), true)?, &half)?;
    if key.is_some() {
        crypt::copy_key(&store.path, to)?;
    }
    std::fs::rename(&half, to)?;
    Ok(())
}

/// Whether nothing in a database is damaged.
pub(crate) fn whole(db: &Connection, file: &Path) -> Result<()> {
    let fine: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    if fine == "ok" { Ok(()) } else { Err(Error::Broken(format!("{} is damaged: {fine}", file.display()))) }
}

/// Whether a file is a database that's whole.
pub fn check(file: &Path, by: Keys) -> Result<()> {
    whole(&open(file, by)?, file)
}

/// What has the key of a file, if it's encrypted.
pub type Keys<'a> = Option<&'a dyn KeyService>;

fn open(file: &Path, by: Keys) -> Result<Connection> {
    // it's only read, whatever happens
    connect(file, crypt::for_file(file, by)?.as_ref(), true)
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
pub fn made(dir: &Path) -> Vec<PathBuf> {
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
        let _ = std::fs::remove_file(crypt::key_file(&p));
        std::fs::remove_file(p)?;
    }
    Ok(to)
}

/// Puts a copy into the place of the database, with the server stopped. What was there stays next to it, under the name that's given back.
/// That's for going back to the version before after an update, or to a backup after something worse. What's to be done is written down first, so
/// that whatever cuts it off, the next start brings it to an end.
pub fn go_back(data: &Path, copy: &Path, by: Keys, now: i64) -> Result<String> {
    let _alone = crypt::alone(data)?;
    finish_going_back(data, by, now)?;
    check(copy, by)?;
    crypt::tidy(data);
    let (at, new) = (data.join("server.db"), data.join("server.coming"));
    for old in [new.clone(), crypt::key_file(&new)] {
        let _ = std::fs::remove_file(old);
    }
    std::fs::copy(copy, &new)?;
    std::fs::File::open(&new)?.sync_all()?;
    if crypt::is_plain(copy)? == Some(false) {
        std::fs::copy(crypt::key_file(copy), crypt::key_file(&new))?;
        std::fs::File::open(crypt::key_file(&new))?.sync_all()?;
    }
    // what's still in the other files goes into the one that's put aside. If its key can't be had these go along as they are
    if at.exists() && let Ok(db) = crypt::for_file(&at, by).and_then(|k| connect(&at, k.as_ref(), false)) {
        db.file()?.pragma_update(None, "journal_mode", "DELETE")?;
    }
    let aside = format!("replaced-{}.db", day(now));
    let to = copy.file_name().unwrap_or_default().to_string_lossy();
    let note = data.join(WENT_BACK);
    let half = data.join("went-back.half");
    std::fs::write(&half, serde_json::json!({ "time": now, "to": to, "putAside": aside, "going": true }).to_string())?;
    std::fs::File::open(&half)?.sync_all()?;
    std::fs::rename(half, note)?;
    finish_going_back(data, by, now)?;
    Ok(aside)
}

/// Does what's left to do of going back, if there's anything.
pub fn finish_going_back(data: &Path, by: Keys, now: i64) -> Result<()> {
    let note = data.join(WENT_BACK);
    let Ok(text) = std::fs::read_to_string(&note) else { return Ok(()) };
    let mut v: serde_json::Value = serde_json::from_str(&text)?;
    if v["going"] != true {
        return Ok(());
    }
    let (at, new) = (data.join("server.db"), data.join("server.coming"));
    let aside = data.join(v["putAside"].as_str().unwrap_or("replaced.db"));
    let named = |p: &Path, end: &str| PathBuf::from(format!("{}{end}", p.display()));
    // as long as the new one hasn't taken the place, what's there is the one before
    if new.exists() {
        for end in ["-wal", "-shm", ".key", ""] {
            if named(&at, end).exists() && !named(&aside, end).exists() {
                std::fs::rename(named(&at, end), named(&aside, end))?;
            }
        }
        if crypt::key_file(&new).exists() {
            std::fs::rename(crypt::key_file(&new), crypt::key_file(&at))?;
        }
        std::fs::rename(&new, &at)?;
    }
    // what secrets of webhooks are made of stays the same, and is encrypted as the rest is now
    let key = |f: &Path| if f.exists() { crypt::for_file(f, by).ok().flatten() } else { None };
    if let Ok(is) = crypt::for_file(&at, by) {
        crypt::hooks_file(data, &key(&aside).into_iter().chain(is.clone()).collect::<Vec<_>>(), is.as_ref(), now)?;
    }
    // the older version has no place to write that down. It's done when a newer one runs again
    v.as_object_mut().map(|m| m.remove("going"));
    std::fs::write(&note, v.to_string())?;
    Ok(())
}

pub(crate) const WENT_BACK: &str = "went-back.json";

/// A landscape as it was at a moment, with its images, out of a backup or of the database that's in use. Neither is changed.
pub fn as_it_was(file: &Path, by: Keys, landscape: &str, time: i64) -> Result<(Project, u64)> {
    let db = open(file, by)?;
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
pub fn list(file: &Path, by: Keys) -> Result<Vec<Listed>> {
    let db = open(file, by)?;
    let mut q = db.prepare("SELECT l.id, o.name, l.name, l.created, l.changed, l.deleted IS NOT NULL FROM landscapes l JOIN organizations o ON o.id = l.organization ORDER BY o.name, l.name")?;
    let rows = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
