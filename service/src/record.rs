//! What was done with the server itself: which version ran when, backups that were tried out, keys that were changed, and updates that were
//! announced. It's only ever added to, and is what whoever runs the server can show to others (E07).

use crate::error::Result;
use crate::new_id;
use crate::sql::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

pub const TABLES: &str = "
CREATE TABLE operations (
  id TEXT PRIMARY KEY, time INTEGER NOT NULL, kind TEXT NOT NULL, worked INTEGER NOT NULL, details TEXT NOT NULL
) STRICT;
CREATE INDEX operations_by_kind ON operations (kind, time);
CREATE TRIGGER operations_stay BEFORE UPDATE ON operations BEGIN SELECT RAISE(ABORT, 'what is in the record stays as it is'); END;
CREATE TRIGGER operations_are_kept BEFORE DELETE ON operations BEGIN SELECT RAISE(ABORT, 'what is in the record stays there'); END;
";

pub fn add(t: &Connection, time: i64, kind: &str, worked: bool, details: &Value) -> Result<()> {
    t.execute("INSERT INTO operations (id, time, kind, worked, details) VALUES (?, ?, ?, ?, ?)", params![new_id(), time, kind, worked, details.to_string()])?;
    Ok(())
}

fn read(r: &crate::sql::Row) -> rusqlite::Result<Value> {
    let details: String = r.get(4)?;
    Ok(json!({ "id": r.get::<_, String>(0)?, "time": r.get::<_, i64>(1)?, "kind": r.get::<_, String>(2)?, "worked": r.get::<_, bool>(3)?, "details": serde_json::from_str::<Value>(&details).unwrap_or_default() }))
}

/// The last ones, the newest first.
pub fn all(db: &Connection, most: usize) -> Result<Vec<Value>> {
    let mut q = db.prepare_cached("SELECT id, time, kind, worked, details FROM operations ORDER BY time DESC, rowid DESC LIMIT ?")?;
    Ok(q.query_map([most as i64], read)?.collect::<rusqlite::Result<_>>()?)
}

pub fn last(db: &Connection, kind: &str) -> Result<Option<Value>> {
    Ok(db.prepare_cached("SELECT id, time, kind, worked, details FROM operations WHERE kind = ? ORDER BY time DESC, rowid DESC LIMIT 1")?.query_row([kind], read).optional()?)
}
