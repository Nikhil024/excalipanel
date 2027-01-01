//! The database: one file, by SQLite, or Postgres if that's set. What a landscape is now is its last checkpoint and each change since, so nothing that was
//! acknowledged is ever half there, and any moment in the past can be made again.

use crate::crypt::DataKey;
use crate::error::{Error, Result};
use crate::hex;
use crate::sql::{Address, Connection, How, OptionalExtension, Transaction, params};
use excalidraw_rs::architecture::shared::{Delta, DraftNews, VersionNews};
use excalidraw_rs::architecture::{Id, Project};
use excalidraw_rs::model::FileData;
use rusqlite::OpenFlags;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use zeroize::Zeroizing;

/// Each brings the database one step further. They're never changed once somebody has them, only added to.
const STEPS: &[&str] = &["
CREATE TABLE users (
  id TEXT PRIMARY KEY, issuer TEXT NOT NULL, subject TEXT NOT NULL, email TEXT NOT NULL, name TEXT NOT NULL,
  preferences TEXT NOT NULL DEFAULT '{}', created INTEGER NOT NULL, UNIQUE (issuer, subject)
) STRICT;
CREATE INDEX users_by_email ON users (email);
CREATE TABLE sessions (
  print TEXT PRIMARY KEY, id TEXT NOT NULL UNIQUE, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE, device TEXT NOT NULL,
  created INTEGER NOT NULL, seen INTEGER NOT NULL, ends INTEGER NOT NULL
) STRICT;
CREATE TABLE organizations (
  id TEXT PRIMARY KEY, name TEXT NOT NULL, settings TEXT NOT NULL DEFAULT '{}', created INTEGER NOT NULL
) STRICT;
CREATE TABLE members (
  organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
  role TEXT NOT NULL, everywhere TEXT NOT NULL, joined INTEGER NOT NULL, seen INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (organization, user)
) STRICT;
CREATE TABLE landscapes (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations, name TEXT NOT NULL, made_by TEXT NOT NULL,
  request TEXT, created INTEGER NOT NULL, deleted INTEGER, seq INTEGER NOT NULL, changed INTEGER NOT NULL, UNIQUE (organization, request)
) STRICT;
CREATE TABLE grants (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
  access TEXT NOT NULL, PRIMARY KEY (landscape, user)
) STRICT;
CREATE TABLE teams (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, name TEXT NOT NULL,
  color TEXT NOT NULL DEFAULT '', description TEXT NOT NULL DEFAULT ''
) STRICT;
CREATE TABLE team_members (
  team TEXT NOT NULL REFERENCES teams ON DELETE CASCADE, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE, PRIMARY KEY (team, user)
) STRICT;
CREATE TABLE checkpoints (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, seq INTEGER NOT NULL, time INTEGER NOT NULL, print TEXT NOT NULL,
  project BLOB NOT NULL, PRIMARY KEY (landscape, seq)
) STRICT;
CREATE TABLE changes (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, seq INTEGER NOT NULL, request TEXT, user TEXT, time INTEGER NOT NULL,
  delta TEXT NOT NULL, PRIMARY KEY (landscape, seq), UNIQUE (landscape, request)
) STRICT;
CREATE TABLE images (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, id TEXT NOT NULL, mime TEXT NOT NULL, print TEXT NOT NULL,
  bytes BLOB NOT NULL, PRIMARY KEY (landscape, id)
) STRICT;
CREATE TABLE due (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, day TEXT NOT NULL, done INTEGER NOT NULL, PRIMARY KEY (landscape, day)
) STRICT;
", "
CREATE TABLE mail (
  id TEXT PRIMARY KEY, key TEXT NOT NULL UNIQUE, receiver TEXT NOT NULL, subject TEXT NOT NULL, text TEXT NOT NULL, created INTEGER NOT NULL,
  due INTEGER NOT NULL, tries INTEGER NOT NULL DEFAULT 0, taken INTEGER, sent INTEGER, failed INTEGER
) STRICT;
CREATE INDEX mail_due ON mail (due) WHERE sent IS NULL AND failed IS NULL;
CREATE TABLE invitations (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, email TEXT NOT NULL, role TEXT NOT NULL,
  everywhere TEXT NOT NULL, grants TEXT NOT NULL, made_by TEXT NOT NULL REFERENCES users, created INTEGER NOT NULL, ends INTEGER NOT NULL,
  told INTEGER NOT NULL, times INTEGER NOT NULL DEFAULT 1, used INTEGER, used_by TEXT, revoked INTEGER
) STRICT;
CREATE UNIQUE INDEX invitations_open ON invitations (organization, email) WHERE used IS NULL AND revoked IS NULL;
CREATE INDEX invitations_by_email ON invitations (email);
CREATE TABLE invitation_links (
  print TEXT PRIMARY KEY, invitation TEXT NOT NULL REFERENCES invitations ON DELETE CASCADE
) STRICT;
CREATE TABLE removed (
  organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
  email TEXT NOT NULL, time INTEGER NOT NULL, PRIMARY KEY (organization, user)
) STRICT;
CREATE TABLE domains (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, domain TEXT NOT NULL, word TEXT NOT NULL,
  mode TEXT NOT NULL, role TEXT NOT NULL, everywhere TEXT NOT NULL, created INTEGER NOT NULL, proven INTEGER, checked INTEGER,
  missing INTEGER, UNIQUE (organization, domain)
) STRICT;
CREATE INDEX domains_by_name ON domains (domain);
CREATE TABLE join_requests (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
  words TEXT NOT NULL, created INTEGER NOT NULL, told INTEGER, times INTEGER NOT NULL DEFAULT 0, settled INTEGER, settled_by TEXT,
  outcome TEXT NOT NULL DEFAULT '', reason TEXT NOT NULL DEFAULT ''
) STRICT;
CREATE UNIQUE INDEX join_requests_open ON join_requests (organization, user) WHERE settled IS NULL;
ALTER TABLE members ADD COLUMN steps_hidden INTEGER NOT NULL DEFAULT 0;
CREATE TABLE gone_teams (
  team TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, name TEXT NOT NULL, heir TEXT
) STRICT;
CREATE TABLE activity (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, item TEXT NOT NULL, what TEXT NOT NULL, day INTEGER NOT NULL,
  user TEXT NOT NULL, count INTEGER NOT NULL, last INTEGER NOT NULL, PRIMARY KEY (landscape, item, what, day, user)
) STRICT;
CREATE INDEX activity_by_user ON activity (user, last);
CREATE TABLE counted (
  landscape TEXT PRIMARY KEY REFERENCES landscapes ON DELETE CASCADE, seq INTEGER NOT NULL
) STRICT;
CREATE TABLE technologies (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, name TEXT NOT NULL, description TEXT NOT NULL,
  url TEXT NOT NULL, picture BLOB, made_by TEXT NOT NULL, created INTEGER NOT NULL, changed INTEGER NOT NULL
) STRICT;
CREATE TABLE common_technologies (
  id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT NOT NULL, url TEXT NOT NULL, picture BLOB, created INTEGER NOT NULL, retired INTEGER
) STRICT;
CREATE TABLE proposed_technologies (
  id TEXT PRIMARY KEY, technology TEXT NOT NULL, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, name TEXT NOT NULL,
  description TEXT NOT NULL, url TEXT NOT NULL, picture BLOB, made_by TEXT NOT NULL, created INTEGER NOT NULL, settled INTEGER,
  settled_by TEXT, outcome TEXT NOT NULL DEFAULT '', reason TEXT NOT NULL DEFAULT ''
) STRICT;
CREATE UNIQUE INDEX proposed_open ON proposed_technologies (technology) WHERE settled IS NULL;
", "
CREATE TABLE links (
  id TEXT PRIMARY KEY, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, print TEXT NOT NULL UNIQUE, salt TEXT NOT NULL,
  name TEXT NOT NULL, what TEXT NOT NULL, inside INTEGER NOT NULL, source TEXT NOT NULL, password TEXT, hosts TEXT NOT NULL DEFAULT '[]',
  ends INTEGER, made_by TEXT REFERENCES users ON DELETE SET NULL, created INTEGER NOT NULL
) STRICT;
CREATE INDEX links_of ON links (landscape);
CREATE TABLE link_sessions (
  print TEXT PRIMARY KEY, link TEXT NOT NULL REFERENCES links ON DELETE CASCADE, ends INTEGER NOT NULL
) STRICT;
CREATE INDEX link_sessions_of ON link_sessions (link);
", crate::comments::TABLES, "
CREATE TABLE about (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT;
", crate::keys::TABLES, crate::assistants::TABLES, crate::logs::TABLES, crate::hooks::TABLES, crate::v1::jobs::TABLES, "
ALTER TABLE links ADD COLUMN gone INTEGER NOT NULL DEFAULT 0;
", crate::sso::TABLES, crate::audit::TABLES, crate::stream::TABLES, crate::record::TABLES, crate::releases::TABLES, crate::doors::TABLES, crate::plans::TABLES, crate::recap::TABLES, crate::accounts::TABLES, crate::plans::MORE, crate::pins::TABLES, crate::library::MORE, crate::delivery::TABLES, crate::reviews::TABLES, crate::following::TABLES, crate::digests::TABLES, crate::links::MORE, crate::memories::TABLES, crate::team_access::TABLES, crate::boards::TABLES, crate::hooks::MORE, crate::broken::TABLES, crate::running::TABLES, crate::dashboards::TABLES];

/// After so many changes there's a new checkpoint, so that opening doesn't take longer and longer.
pub const BETWEEN: u64 = 200;

pub struct Store {
    db: Mutex<Connection>,
    pub path: PathBuf,
    /// What it's encrypted with, if it is.
    key: Mutex<Option<DataKey>>,
    /// Its key can't be had, so there's nothing in `db`.
    locked: AtomicBool,
    /// Where it is instead of in a file.
    postgres: Option<Address>,
}

pub(crate) const ANOTHER_KEY: &str = "is no database, or it's encrypted with another key";

/// Opens a database, whatever is in it. That its key is the right one is known after this.
pub fn connect(path: &Path, key: Option<&DataKey>, only_read: bool) -> Result<Connection> {
    let how = if only_read { OpenFlags::SQLITE_OPEN_READ_ONLY } else { OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE };
    let db = rusqlite::Connection::open_with_flags(path, how | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    db.busy_timeout(std::time::Duration::from_secs(10))?;
    if let Some(k) = key {
        // what's sorted goes nowhere but into memory
        db.execute_batch(&Zeroizing::new(format!("PRAGMA key = {}; PRAGMA temp_store = MEMORY;", *k.pragma())))?;
    }
    db.query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(())).map_err(|e| match e.sqlite_error_code() {
        Some(rusqlite::ErrorCode::NotADatabase) => Error::Broken(format!("{} {ANOTHER_KEY}", path.display())),
        _ => e.into(),
    })?;
    Ok(Connection::File(db))
}

/// One with nothing in it.
fn nothing() -> Result<Connection> {
    Ok(Connection::File(rusqlite::Connection::open_in_memory()?))
}

fn packed(b: &[u8]) -> Result<Vec<u8>> {
    let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast());
    z.write_all(b)?;
    Ok(z.finish()?)
}

fn unpacked(b: &[u8]) -> Result<Vec<u8>> {
    let mut out = vec![];
    flate2::read::GzDecoder::new(b).read_to_end(&mut out)?;
    Ok(out)
}

/// What a project is without its images, as it's kept and sent.
pub fn to_json(p: &Project) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(&Project { files: Default::default(), ..p.clone() })?)
}

pub fn digest(b: &[u8]) -> String {
    hex(&Sha256::digest(b))
}

impl Store {
    pub fn open(path: &Path, key: Option<DataKey>) -> Result<Store> {
        let db = opened(path, key.as_ref())?;
        Ok(Store { db: Mutex::new(db), path: path.into(), key: Mutex::new(key), locked: AtomicBool::new(false), postgres: None })
    }

    /// One in Postgres. `path` is what the file with its key is next to, and copies of it. The key is only for these.
    pub fn open_in(at: &Address, how: How, path: &Path, key: Option<DataKey>) -> Result<Store> {
        let db = opened_in(at, how, path, key.as_ref())?;
        Ok(Store { db: Mutex::new(db), path: path.into(), key: Mutex::new(key), locked: AtomicBool::new(false), postgres: Some(at.clone()) })
    }

    /// One that waits for its key.
    pub fn shut(path: &Path, postgres: Option<&Address>) -> Result<Store> {
        Ok(Store { db: Mutex::new(nothing()?), path: path.into(), key: Mutex::default(), locked: AtomicBool::new(true), postgres: postgres.cloned() })
    }

    pub fn postgres(&self) -> Option<&Address> {
        self.postgres.as_ref()
    }

    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::SeqCst)
    }

    /// Forgets the key, and all that was read with it. Whatever is asked of it from now on goes wrong.
    pub fn lock(&self) -> Result<()> {
        self.locked.store(true, Ordering::SeqCst);
        *self.db() = nothing()?;
        *self.key.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(())
    }

    pub fn unlock(&self, key: Option<DataKey>) -> Result<()> {
        *self.db() = match &self.postgres {
            None => opened(&self.path, key.as_ref())?,
            Some(a) => opened_in(a, How::Server, &self.path, key.as_ref())?,
        };
        *self.key.lock().unwrap_or_else(|e| e.into_inner()) = key;
        self.locked.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn key(&self) -> Option<DataKey> {
        self.key.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// How far the database of this server goes. One that's further is of a newer one.
    pub fn steps() -> usize {
        STEPS.len()
    }
}

/// Copies a database as it is before it's brought up to date, so that the version before can be gone back to. Gives the name of the copy.
fn kept_before(db: &Connection, path: &Path, key: Option<&DataKey>, at: usize) -> Result<String> {
    let half = path.with_file_name(format!("before-{at}.half"));
    let _ = std::fs::remove_file(&half);
    let mut copy = connect(&half, key, false)?;
    rusqlite::backup::Backup::new(db.file()?, copy.file_mut()?)?.run_to_completion(1000, std::time::Duration::ZERO, None)?;
    copy.file()?.pragma_update(None, "journal_mode", "DELETE")?;
    crate::backups::whole(&copy, &half)?;
    drop(copy);
    named_before(path, key, at, &half)
}

/// Has such a copy, which is whole now, be the only one.
fn named_before(path: &Path, key: Option<&DataKey>, at: usize, half: &Path) -> Result<String> {
    let to = path.with_file_name(format!("before-{at}.db"));
    if key.is_some() {
        crate::crypt::copy_key(path, &to)?;
    }
    std::fs::rename(half, &to)?;
    // one is enough to go back, and each is as large as all there is
    for f in std::fs::read_dir(path.parent().unwrap_or(Path::new("."))).into_iter().flatten().flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n.starts_with("before-") && (n.ends_with(".db") || n.ends_with(".db.key")) && !n.starts_with(&format!("before-{at}.db")) {
            let _ = std::fs::remove_file(f.path());
        }
    }
    Ok(to.file_name().unwrap_or_default().to_string_lossy().into_owned())
}

/// Opens it and brings it up to date.
fn opened(path: &Path, key: Option<&DataKey>) -> Result<Connection> {
    up_to(path, key, STEPS)
}

/// A database as an older server made it, for tests of getting from there to here and back.
#[doc(hidden)]
pub fn older(path: &Path, key: Option<&DataKey>, steps: usize) -> Result<Connection> {
    up_to(path, key, &STEPS[..steps])
}

/// Makes a database with the tables of a step, and nothing in them.
pub(crate) fn empty(path: &Path, key: Option<&DataKey>, step: usize) -> Result<Connection> {
    let mut db = connect(path, key, false)?;
    tables(&mut db, &STEPS[..step])?;
    Ok(db)
}

/// Such a one that's in memory only, to see what there is in a step.
pub(crate) fn sample(step: usize) -> Result<Connection> {
    let mut db = nothing()?;
    tables(&mut db, STEPS.get(..step).ok_or_else(|| Error::Broken("it's from a newer version of the server".into()))?)?;
    Ok(db)
}

fn tables(db: &mut Connection, all: &[&str]) -> Result<()> {
    let at = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? as usize;
    for (i, step) in all.iter().enumerate().skip(at) {
        let t = db.transaction()?;
        t.execute_batch(step)?;
        t.file()?.pragma_update(None, "user_version", i as i64 + 1)?;
        t.commit()?;
    }
    Ok(())
}

fn up_to(path: &Path, key: Option<&DataKey>, all: &[&str]) -> Result<Connection> {
    if let Some(dir) = path.parent() {
        excalidraw_rs::app::private_dir(dir)?;
    }
    let mut db = connect(path, key, false)?;
    // what's committed is on the disk, also if the power goes
    db.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;")?;
    let at = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? as usize;
    if at > all.len() {
        return Err(Error::Broken(format!("{} is from a newer version of the server", path.display())));
    }
    let before = if at > 0 && at < all.len() { Some(kept_before(&db, path, key, at).map_err(|e| Error::Broken(format!("there has to be a copy before the database is brought up to date, and that didn't work: {e}")))?) } else { None };
    tables(&mut db, all)?;
    if all.len() > 5 {
        renamed(&db, false)?;
    }
    if let Some(b) = before {
        copied_before(&db, b)?;
    }
    Ok(db)
}

fn copied_before(db: &Connection, copy: String) -> Result<()> {
    db.execute("INSERT INTO about (key, value) VALUES ('before', ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value", [copy])?;
    Ok(())
}

/// What a database in Postgres is made with first. It has how far it is, and a mark of the server that uses it.
const FIRST: &str = "CREATE TABLE excalipanel (step BIGINT NOT NULL, mark TEXT);
INSERT INTO excalipanel (step) VALUES (0);
CREATE FUNCTION excalipanel_stays() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION USING MESSAGE = TG_ARGV[0], ERRCODE = 'integrity_constraint_violation'; END $$";

/// How far a database in Postgres is. Nothing if there's none yet.
pub(crate) fn step_of(db: &Connection) -> Result<Option<usize>> {
    if db.query_row("SELECT to_regclass(quote_ident(current_schema()) || '.excalipanel') IS NULL", [], |r| r.get(0))? {
        return Ok(None);
    }
    Ok(Some(db.query_row("SELECT step FROM excalipanel", [], |r| r.get::<_, i64>(0))? as usize))
}

/// Brings the tables in Postgres from one step to another, as a part of something larger. They're the same steps, in other words.
pub(crate) fn steps_in(t: &Connection, from: Option<usize>, to: usize) -> Result<()> {
    if from.is_none() {
        t.postgres()?.raw(FIRST)?;
    }
    for step in STEPS.get(from.unwrap_or(0)..to).unwrap_or_default() {
        t.execute_batch(step)?;
    }
    t.execute("UPDATE excalipanel SET step = ?", [to as i64])?;
    Ok(())
}

/// Opens it in Postgres and brings it up to date.
fn opened_in(at: &Address, how: How, path: &Path, key: Option<&DataKey>) -> Result<Connection> {
    let mut db = Connection::to(at, how)?;
    let (is, new) = (step_of(&db)?, STEPS.len());
    match is {
        Some(n) if n > new => return Err(Error::Broken(format!("{at} is from a newer version of the server"))),
        None if path.with_file_name("server.db").exists() && how == How::Server => {
            let file = path.with_file_name("server.db");
            return Err(Error::Conflict(format!("There's data in {}, and none in {at}. Move it there first: excalipanel-server move --to and the address. Or put that file somewhere else, to begin with nothing", file.display())));
        }
        None if how != How::Server => return Err(Error::Bad(format!("There's no data in {at}"))),
        Some(n) if n < new && how != How::Server => return Err(Error::Conflict(format!("{at} is from an older version of the server. Start this one once first"))),
        Some(n) if n == new => {}
        _ => {
            let before = is.map(|n| {
                let half = path.with_file_name(format!("before-{n}.half"));
                crate::moving::into_file(at, &half, key)?;
                named_before(path, key, n, &half)
            }).transpose().map_err(|e| Error::Broken(format!("there has to be a copy before the database is brought up to date, and that didn't work: {e}")))?;
            // all of them or none, as Postgres can also take back tables
            let t = db.transaction()?;
            steps_in(&t, is, new)?;
            if let Some(b) = before {
                copied_before(&t, b)?;
            }
            t.commit()?;
        }
    }
    if how == How::Server {
        db.postgres()?.has_it()?;
        renamed(&db, false)?;
    }
    Ok(db)
}

impl Store {
    /// What this database is called. A backup of it has another name, so that whoever had a copy of what came after that can tell.
    pub fn name(&self) -> Result<String> {
        Ok(self.db().query_row("SELECT value FROM about WHERE key = 'name'", [], |r| r.get(0))?)
    }

    pub fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Does several things together or not at all.
    pub fn all<T>(&self, f: impl FnOnce(&Transaction) -> Result<T>) -> Result<T> {
        let mut db = self.db();
        let t = db.transaction()?;
        let out = f(&t)?;
        t.commit()?;
        Ok(out)
    }

    /// Adds a landscape with what's in a project. Its images have to be whole.
    pub fn add_landscape(&self, organization: &str, user: &str, request: Option<&str>, p: &Project, now: i64) -> Result<Id> {
        self.all(|t| add_landscape(t, organization, user, request, p, now))
    }

    /// The number of the last change of a landscape.
    pub fn seq(&self, landscape: &str) -> Result<u64> {
        let n = self.db().query_row("SELECT seq FROM landscapes WHERE id = ? AND deleted IS NULL", [landscape], |r| r.get::<_, i64>(0)).optional()?;
        n.map(|n| n as u64).ok_or(Error::NotFound)
    }

    /// The project as it is now, with the number of its last change.
    pub fn landscape(&self, id: &str) -> Result<(Project, u64)> {
        self.seq(id)?;
        project_at(&self.db(), id, None)
    }

    /// As it was after a change.
    pub fn landscape_at(&self, id: &str, seq: u64) -> Result<(Project, u64)> {
        self.seq(id)?;
        project_at(&self.db(), id, Some(seq))
    }

    /// Keeps a change. It counts once this is back.
    pub fn add_change(&self, landscape: &str, user: Option<&str>, d: &Delta, p: &Project) -> Result<()> {
        self.all(|t| {
            let request = Some(&d.request).filter(|r| !r.is_empty());
            t.execute(
                "INSERT INTO changes (landscape, seq, request, user, time, delta) VALUES (?, ?, ?, ?, ?, ?)",
                params![landscape, d.seq as i64, request, user, d.time, serde_json::to_string(d)?],
            )?;
            // somebody else would have the same number, if there were two servers
            let n = t.execute(
                "UPDATE landscapes SET seq = ?1, changed = ?2, name = ?3 WHERE id = ?4 AND seq = ?1 - 1 AND deleted IS NULL",
                params![d.seq as i64, d.time, p.model.landscape.name, landscape],
            )?;
            if n != 1 {
                return Err(Error::Conflict("The landscape isn't there any more, or something else changed it.".into()));
            }
            // whatever gets the same id one day, a link to what's gone doesn't show it
            let versions = d.versions.iter().filter_map(|v| if let VersionNews::Gone(id) = v { Some(("version", id)) } else { None });
            let drafts = d.drafts.iter().filter_map(|n| if let DraftNews::Gone(id) = n { Some(("draft", id)) } else { None });
            for (kind, id) in versions.chain(drafts) {
                t.execute("UPDATE links SET gone = 1 WHERE landscape = ? AND source ->> 'kind' = ? AND source ->> 'id' = ?", params![landscape, kind, id])?;
            }
            if d.seq.is_multiple_of(BETWEEN) {
                checkpoint(t, landscape, d.seq, p, d.time)?;
            }
            crate::reviews::after(t, landscape, user, d, p)?;
            crate::audit::changed(t, landscape, user, d, &p.model.landscape.name)
        })
    }

    /// The changes after a number, in order. Nothing if one of them isn't there any more.
    pub fn changes_after(&self, landscape: &str, seq: u64, most: usize) -> Result<Option<Vec<Delta>>> {
        let db = self.db();
        let mut q = db.prepare_cached("SELECT delta FROM changes WHERE landscape = ? AND seq > ? ORDER BY seq LIMIT ?")?;
        let rows = q.query_map(params![landscape, seq as i64, most as i64 + 1], |r| r.get::<_, String>(0))?;
        let mut out: Vec<Delta> = vec![];
        for r in rows {
            out.push(serde_json::from_str(&r?)?);
        }
        let whole = out.iter().enumerate().all(|(i, d)| d.seq == seq + 1 + i as u64);
        Ok((whole && out.len() <= most).then_some(out))
    }

    /// What came of a request, if it was done already.
    pub fn done(&self, landscape: &str, request: &str) -> Result<Option<Delta>> {
        let db = self.db();
        let found: Option<String> = db.query_row("SELECT delta FROM changes WHERE landscape = ? AND request = ?", params![landscape, request], |r| r.get(0)).optional()?;
        found.map(|d| serde_json::from_str(&d).map_err(Into::into)).transpose()
    }

    pub fn image(&self, landscape: &str, id: &str) -> Result<Option<FileData>> {
        let db = self.db();
        let found = db.query_row("SELECT mime, bytes FROM images WHERE landscape = ? AND id = ?", params![landscape, id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?)));
        Ok(found.optional()?.map(|(mime, bytes)| {
            let mut f = FileData::from_bytes(&mime, &bytes);
            f.id = id.into();
            f
        }))
    }

    pub fn has_image(&self, landscape: &str, id: &str) -> Result<bool> {
        Ok(self.db().query_row("SELECT 1 FROM images WHERE landscape = ? AND id = ?", params![landscape, id], |_| Ok(())).optional()?.is_some())
    }

    pub fn put_image(&self, landscape: &str, f: &FileData) -> Result<()> {
        self.all(|t| put_image(t, landscape, f))
    }

    /// Every image with what tells whether it's still the same, to compare a copy with.
    pub fn image_prints(&self, landscape: &str) -> Result<Vec<(Id, String)>> {
        let db = self.db();
        let mut q = db.prepare_cached("SELECT id, print FROM images WHERE landscape = ? ORDER BY id")?;
        let rows = q.query_map([landscape], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

/// Gives a database a name, or another one if it has one and `anew`.
pub fn renamed(db: &Connection, anew: bool) -> Result<()> {
    let q = if anew { "INSERT INTO about (key, value) VALUES ('name', ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value" } else { "INSERT OR IGNORE INTO about (key, value) VALUES ('name', ?)" };
    db.execute(q, [crate::new_id()])?;
    Ok(())
}

/// The same as a part of something larger, such as looking at who may.
pub fn add_landscape(t: &Connection, organization: &str, user: &str, request: Option<&str>, p: &Project, now: i64) -> Result<Id> {
    let whole = p;
    // these are beside a landscape here
    let p = &Project { releases: vec![], memories: vec![], looks: vec![], dashboards: vec![], ..p.clone() };
    if let Some(r) = request
        && let Some(id) = t.query_row("SELECT id FROM landscapes WHERE organization = ? AND request = ?", params![organization, r], |r| r.get(0)).optional()?
    {
        // it was asked for before, and only the answer got lost
        return Ok(id);
    }
    let id = crate::new_id();
    let name = &p.model.landscape.name;
    t.execute(
        "INSERT INTO landscapes (id, organization, name, made_by, request, created, seq, changed) VALUES (?, ?, ?, ?, ?, ?, 0, ?)",
        params![id, organization, name, user, request, now, now],
    )?;
    checkpoint(t, &id, 0, p, now)?;
    for f in p.files.values() {
        put_image(t, &id, f)?;
    }
    crate::delivery::arrived(t, &id, user, &whole.releases, now)?;
    crate::memories::arrived(t, &id, user, &whole.memories)?;
    crate::running::arrived(t, &id, user, whole, now)?;
    crate::dashboards::arrived(t, &id, user, whole, now)?;
    crate::reviews::arrived(t, &id, user, p, now)?;
    Ok(id)
}

fn put_image(t: &Connection, landscape: &str, f: &FileData) -> Result<()> {
    let bytes = f.bytes().ok_or_else(|| Error::Bad("An image can't be read.".into()))?;
    let print = digest(&bytes);
    let known: Option<String> = t.query_row("SELECT print FROM images WHERE landscape = ? AND id = ?", params![landscape, f.id], |r| r.get(0)).optional()?;
    match known {
        // an image never becomes another one, as versions show it too
        Some(k) if k != print => Err(Error::Conflict("There's another image with the same id.".into())),
        Some(_) => Ok(()),
        None => {
            t.execute("INSERT INTO images (landscape, id, mime, print, bytes) VALUES (?, ?, ?, ?, ?)", params![landscape, f.id, f.mime_type, print, bytes])?;
            Ok(())
        }
    }
}

fn checkpoint(t: &Connection, landscape: &str, seq: u64, p: &Project, now: i64) -> Result<()> {
    let json = to_json(p)?;
    t.execute(
        "INSERT INTO checkpoints (landscape, seq, time, print, project) VALUES (?, ?, ?, ?, ?)",
        params![landscape, seq as i64, now, digest(&json), packed(&json)?],
    )?;
    Ok(())
}

/// Puts a project together again: from a checkpoint, and each change after it. Also one that was deleted, as long as it's kept.
pub fn project_at(db: &Connection, landscape: &str, seq: Option<u64>) -> Result<(Project, u64)> {
    let most = seq.map_or(i64::MAX, |s| s as i64);
    let q = "SELECT c.seq, c.print, c.project FROM checkpoints c JOIN landscapes l ON l.id = c.landscape WHERE c.landscape = ? AND c.seq <= ? ORDER BY c.seq DESC LIMIT 1";
    let found = db.query_row(q, params![landscape, most], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Vec<u8>>(2)?))).optional()?;
    let (at, print, blob) = found.ok_or(Error::NotFound)?;
    let json = unpacked(&blob)?;
    if digest(&json) != print {
        return Err(Error::Broken(format!("the checkpoint {at} of {landscape} is damaged")));
    }
    let mut p: Project = serde_json::from_slice(&json)?;
    let mut now = at as u64;
    let mut q = db.prepare_cached("SELECT delta FROM changes WHERE landscape = ? AND seq > ? AND seq <= ? ORDER BY seq")?;
    let rows = q.query_map(params![landscape, at, most], |r| r.get::<_, String>(0))?;
    for r in rows {
        let d: Delta = serde_json::from_str(&r?)?;
        if d.seq != now + 1 {
            return Err(Error::Broken(format!("the change {} of {landscape} is missing", now + 1)));
        }
        d.apply(&mut p).map_err(|e| Error::Broken(format!("the change {} of {landscape} doesn't fit: {e}", d.seq)))?;
        now = d.seq;
    }
    if seq.is_some_and(|s| s != now) {
        return Err(Error::NotFound);
    }
    Ok((p, now))
}
