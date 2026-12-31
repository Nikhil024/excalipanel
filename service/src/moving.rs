//! Takes all there is from a file to Postgres or back: for whoever wants the other one, for backups, and for going back to one. It's all or nothing,
//! where it came from is only read, and what arrived is read again and has to be the same, table by table.

use crate::backups::{self, Keys};
use crate::crypt::{self, DataKey};
use crate::error::{Error, Result};
use crate::sql::{Address, Connection, How};
use crate::store::{self, connect};
use rusqlite::types::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

/// What's written into the folder of a file whose data is in Postgres now, so that nobody goes on with the file by mistake.
pub const MOVED: &str = "moved.json";

/// A table: what it's called, its columns with what's in them, and whether its numbers are never used twice.
struct Table {
    name: String,
    /// The first one has the order that they were put in.
    columns: Vec<(String, String)>,
    counts: bool,
}

/// What got from one place to another.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub table: String,
    pub rows: u64,
    pub print: String,
}

/// The tables that there are after a step, each after those that it needs.
fn tables(step: usize) -> Result<Vec<Table>> {
    let db = store::sample(step)?;
    let mut waiting = vec![];
    for name in names(&db)? {
        let at = |q: &str| -> Result<Vec<(String, String, i64)>> { Ok(db.prepare(q)?.query_map([&name], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?) };
        let all = at("SELECT name, type, pk FROM pragma_table_info(?) ORDER BY cid")?;
        let needs: Vec<String> = at("SELECT \"table\", \"from\", 0 FROM pragma_foreign_key_list(?)")?.into_iter().map(|x| x.0).filter(|t| *t != name).collect();
        // a number that's the key of a table is that of its order already
        let own = all.iter().position(|c| c.1 == "INTEGER" && c.2 == 1 && all.iter().filter(|c| c.2 > 0).count() == 1);
        let mut columns: Vec<(String, String)> = all.into_iter().map(|c| (c.0, c.1)).collect();
        match own {
            Some(i) => columns.swap(0, i),
            None => columns.insert(0, ("rowid".into(), "INTEGER".into())),
        }
        waiting.push((Table { counts: own.is_some(), name, columns }, needs));
    }
    let mut out: Vec<Table> = vec![];
    while !waiting.is_empty() {
        let i = waiting.iter().position(|(_, n)| n.iter().all(|n| out.iter().any(|t| t.name == *n))).ok_or_else(|| Error::Broken("two tables need each other".into()))?;
        out.push(waiting.remove(i).0);
    }
    Ok(out)
}

fn names(file: &Connection) -> Result<Vec<String>> {
    let mut q = file.prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?;
    Ok(q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

fn step(file: &Connection) -> Result<usize> {
    Ok(file.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? as usize)
}

/// What tells whether two tables have the same in them.
#[derive(Default)]
struct Sum(u64, Sha256);

impl Sum {
    fn add(&mut self, row: &[Value]) {
        self.0 += 1;
        for v in row {
            let (kind, b): (u8, &[u8]) = match v {
                Value::Null => (0, &[]),
                Value::Integer(n) => (1, &n.to_be_bytes()),
                Value::Real(n) => (2, &n.to_be_bytes()),
                Value::Text(s) => (3, s.as_bytes()),
                Value::Blob(b) => (4, b),
            };
            self.1.update([kind]);
            self.1.update((b.len() as u64).to_be_bytes());
            self.1.update(b);
        }
    }

    fn done(self, table: &Table) -> Moved {
        Moved { table: table.name.clone(), rows: self.0, print: crate::hex(&self.1.finalize()) }
    }
}

impl Table {
    fn list(&self) -> String {
        self.columns.iter().map(|c| format!("\"{}\"", c.0)).collect::<Vec<_>>().join(", ")
    }

    fn select(&self) -> String {
        format!("SELECT {} FROM \"{}\" ORDER BY \"{}\"", self.list(), self.name, self.columns[0].0)
    }

    /// Goes through all of it, one row after the other.
    fn each(&self, db: &Connection, mut f: impl FnMut(&[Value]) -> Result<()>) -> Result<()> {
        if let Connection::Postgres(p) = db {
            return p.each(&self.select(), f);
        }
        let mut q = db.prepare(&self.select())?;
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            f(&(0..self.columns.len()).map(|i| r.get(i)).collect::<rusqlite::Result<Vec<Value>>>()?)?;
        }
        Ok(())
    }

    fn sum(&self, db: &Connection) -> Result<Moved> {
        let mut s = Sum::default();
        self.each(db, |r| {
            s.add(r);
            Ok(())
        })?;
        Ok(s.done(self))
    }

    /// The highest number that was ever given out in it.
    fn last(&self, db: &Connection) -> Result<i64> {
        let most: Option<i64> = db.query_row(&format!("SELECT max(\"{}\") FROM \"{}\"", self.columns[0].0, self.name), [], |r| r.get(0))?;
        let given: Option<i64> = match db {
            _ if !self.counts => None,
            Connection::File(_) => db.query_row("SELECT max(seq) FROM sqlite_sequence WHERE name = ?", [&self.name], |r| r.get(0))?,
            Connection::Postgres(_) => db.query_row("SELECT pg_sequence_last_value(pg_get_serial_sequence(?, ?)::regclass)", [&self.name, &self.columns[0].0], |r| r.get(0))?,
        };
        Ok(most.unwrap_or(0).max(given.unwrap_or(0)))
    }

    fn goes_on_after(&self, db: &Connection, last: i64) -> Result<()> {
        match db {
            _ if last == 0 => {}
            Connection::File(_) if self.counts => {
                db.execute("DELETE FROM sqlite_sequence WHERE name = ?", [&self.name])?;
                db.execute("INSERT INTO sqlite_sequence (name, seq) VALUES (?, ?)", crate::sql::params![self.name, last])?;
            }
            Connection::File(_) => {}
            Connection::Postgres(_) => db.query_row("SELECT setval(pg_get_serial_sequence(?, ?), ?)", crate::sql::params![self.name, self.columns[0].0, last], |_| Ok(()))?,
        }
        Ok(())
    }

    fn copy(&self, from: &Connection, to: &Connection) -> Result<Moved> {
        let mut sum = Sum::default();
        match to {
            Connection::File(_) => {
                let q = format!("INSERT INTO \"{}\" ({}) VALUES ({})", self.name, self.list(), vec!["?"; self.columns.len()].join(", "));
                let mut q = to.file()?.prepare(&q)?;
                self.each(from, |r| {
                    sum.add(r);
                    q.execute(rusqlite::params_from_iter(r))?;
                    Ok(())
                })?;
            }
            Connection::Postgres(p) => {
                let mut q = from.prepare(&self.select())?;
                let mut rows = q.query([])?;
                p.fill(&self.name, &self.columns, &mut || {
                    let Some(r) = rows.next()? else { return Ok(None) };
                    let r: Vec<Value> = (0..self.columns.len()).map(|i| r.get(i)).collect::<rusqlite::Result<_>>()?;
                    sum.add(&r);
                    Ok(Some(r))
                })?;
            }
        }
        self.goes_on_after(to, self.last(from)?)?;
        let sum = sum.done(self);
        if self.sum(to)? != sum {
            return Err(Error::Broken(format!("not everything of {} arrived, so nothing was changed", self.name)));
        }
        Ok(sum)
    }
}

/// Puts all that's in a file into Postgres, which has nothing yet, as a part of something larger there.
fn into_postgres(file: &Connection, t: &Connection) -> Result<Vec<Moved>> {
    let at = step(file)?;
    let all = tables(at)?;
    let mut known: Vec<&String> = all.iter().map(|t| &t.name).collect();
    known.sort();
    if at == 0 || names(file)?.iter().collect::<Vec<_>>() != known {
        return Err(Error::Broken("the file has other tables than a server makes".into()));
    }
    store::steps_in(t, None, at)?;
    all.iter().map(|x| x.copy(file, t)).collect()
}

/// Writes all that's in Postgres into a new file. What's read has to be from one moment, so it's a part of something that's begun already.
fn out_of(t: &Connection, file: &Path, key: Option<&DataKey>) -> Result<Vec<Moved>> {
    let at = store::step_of(t)?.ok_or_else(|| Error::Bad("There's no data in Postgres.".into()))?;
    let all = tables(at)?;
    let _ = std::fs::remove_file(file);
    let mut to = store::empty(file, key, at)?;
    let w = to.transaction()?;
    let done = all.iter().map(|x| x.copy(t, &w)).collect::<Result<Vec<_>>>()?;
    w.commit()?;
    backups::whole(&to, file)?;
    Ok(done)
}

/// Writes a file with all that's in Postgres at this moment, while everybody goes on.
pub(crate) fn into_file(at: &Address, file: &Path, key: Option<&DataKey>) -> Result<Vec<Moved>> {
    let db = Connection::to(at, How::Beside)?;
    db.postgres()?.begin_reading()?;
    out_of(&db, file, key)
}

/// Moves the data of a server that's stopped from its file to Postgres. The file stays as it is.
pub fn to_postgres(data: &Path, at: &Address, by: Keys, now: i64) -> Result<Vec<Moved>> {
    let _alone = crypt::alone(data)?;
    backups::finish_going_back(data, by, now)?;
    let from = data.join("server.db");
    if crypt::is_plain(&from)?.is_none() {
        return Err(Error::Bad(format!("There's no data in {}", from.display())));
    }
    let key = crypt::for_server(data, by, now)?;
    let file = connect(&from, key.as_ref(), true)?;
    backups::whole(&file, &from)?;
    let mut db = Connection::to(at, How::Alone)?;
    let q = "SELECT (SELECT count(*) FROM pg_class WHERE relnamespace = quote_ident(current_schema())::regnamespace) + (SELECT count(*) FROM pg_proc WHERE pronamespace = quote_ident(current_schema())::regnamespace)";
    if db.query_row(q, [], |r| r.get::<_, i64>(0))? > 0 {
        return Err(Error::Conflict(format!("There's something in {at} already. It has to be empty, so nothing was changed.")));
    }
    // what secrets of webhooks are made of is encrypted with this one, and backups are from now on
    if key.is_some() {
        crypt::copy_key(&from, &data.join(crypt::POSTGRES))?;
    }
    let t = db.transaction()?;
    let done = into_postgres(&file, &t)?;
    t.commit()?;
    std::fs::write(data.join(MOVED), serde_json::json!({ "time": now, "to": at.to_string() }).to_string())?;
    Ok(done)
}

/// And back into a file that isn't there yet. What's in Postgres stays.
pub fn to_file(data: &Path, at: &Address, to: &Path, by: Keys, now: i64) -> Result<Vec<Moved>> {
    let _alone = crypt::alone(data)?;
    if to.exists() || crypt::key_file(to).exists() {
        return Err(Error::Conflict(format!("{} is there already, or its key. Put it somewhere else first. Nothing was changed.", to.display())));
    }
    let key = crypt::of_postgres(data, by, now)?;
    let db = Connection::to(at, How::Alone)?;
    db.postgres()?.begin_reading()?;
    let half = to.with_extension("half");
    let done = out_of(&db, &half, key.as_ref())?;
    std::fs::File::open(&half)?.sync_all()?;
    if key.is_some() {
        crypt::copy_key(&data.join(crypt::POSTGRES), to)?;
    }
    std::fs::rename(&half, to)?;
    if to == data.join("server.db") {
        let _ = std::fs::remove_file(data.join(MOVED));
    }
    Ok(done)
}

/// Has Postgres have what's in a copy, with the server stopped. What was there is written into a file first, whose name is given back.
pub fn go_back(data: &Path, at: &Address, copy: &Path, by: Keys, now: i64) -> Result<String> {
    let _alone = crypt::alone(data)?;
    let file = connect(copy, crypt::for_file(copy, by)?.as_ref(), true)?;
    backups::whole(&file, copy)?;
    crypt::tidy(data);
    let key = crypt::of_postgres(data, by, now)?;
    let mut db = Connection::to(at, How::Alone)?;
    let t = db.transaction()?;
    let aside = format!("replaced-{}.db", backups::day(now));
    if let Some(step) = store::step_of(&t)? {
        if step > store::Store::steps() {
            return Err(Error::Conflict("What's in Postgres is from a newer version of the server. Do this with that version, and start the older one after it.".into()));
        }
        let (to, half) = (data.join(&aside), data.join(&aside).with_extension("half"));
        out_of(&t, &half, key.as_ref())?;
        std::fs::File::open(&half)?.sync_all()?;
        if key.is_some() {
            crypt::copy_key(&data.join(crypt::POSTGRES), &to)?;
        }
        std::fs::rename(half, to)?;
        let all: Vec<String> = tables(step)?.iter().map(|t| format!("\"{}\"", t.name)).collect();
        t.postgres()?.raw(&format!("DROP TABLE {}, excalipanel CASCADE; DROP FUNCTION excalipanel_stays()", all.join(", ")))?;
    }
    into_postgres(&file, &t)?;
    let to = copy.file_name().unwrap_or_default().to_string_lossy();
    let half = data.join("went-back.half");
    std::fs::write(&half, serde_json::json!({ "time": now, "to": to, "putAside": aside }).to_string())?;
    t.commit()?;
    std::fs::rename(half, data.join(backups::WENT_BACK))?;
    Ok(aside)
}
