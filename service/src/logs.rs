//! What was done to landscapes, for programs (I09): each change with who, when and what it was, what's in it one by one, and counts for some days.
//!
//! It's worked out of `changes`, where all of it is, and noted in tables that can be looked through, the first time that somebody asks after a
//! change. A change itself has whole records before and after, with keys and passwords that somebody took out of a text since. So what's told
//! of it is only what the history in the app tells, and never the change as it is.

use crate::activity::day_of;
use crate::error::{Error, Result};
use crate::orgs::caller;
use crate::policy::Right;
use crate::Service;
use crate::sql::{Connection, OptionalExtension, Row, params};
use chrono::{Datelike, Days, Local, NaiveDate, TimeZone};
use excalidraw_rs::architecture::shared::{Delta, DraftNews, VersionNews};
use excalidraw_rs::architecture::{Change, ChangeSet, FieldChange, Id, Kind, Model, Record, history, without_secrets};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// `names` has whoever did something as they're told to others, so that a program is never taken for a person.
/// `touched` has a proposal in `draft` if it was changed in there, and that's gone as soon as the proposal is.
pub const TABLES: &str = "
CREATE VIEW names AS SELECT u.id, EXISTS (SELECT 1 FROM keys x WHERE x.id = u.id) AS program,
  u.name || CASE WHEN EXISTS (SELECT 1 FROM keys x WHERE x.id = u.id AND x.person IS NULL) THEN ' (program)' ELSE '' END AS name FROM users u;
CREATE TABLE deeds (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, seq INTEGER NOT NULL, time INTEGER NOT NULL, user TEXT, name TEXT NOT NULL,
  deed TEXT NOT NULL, label TEXT NOT NULL, reason TEXT NOT NULL, subject TEXT, draft TEXT, PRIMARY KEY (landscape, seq)
) STRICT;
CREATE INDEX deeds_by_time ON deeds (landscape, time, seq);
CREATE TABLE touched (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, seq INTEGER NOT NULL, draft TEXT NOT NULL, kind TEXT NOT NULL, record TEXT NOT NULL,
  name TEXT NOT NULL, how TEXT NOT NULL, PRIMARY KEY (landscape, seq, draft, kind, record)
) STRICT;
CREATE INDEX touched_by_record ON touched (landscape, kind, record);
";

/// What kind of thing was done. Most are called as in the history of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Done {
    /// Only added something.
    Create,
    Edit,
    /// Only took something away. If the subject is a `version` or a `draft`, that was deleted.
    Delete,
    Undo,
    Redo,
    /// Merged a proposal.
    Merge,
    /// Went back to a version.
    Revert,
    /// Kept a version.
    Version,
    /// Began a proposal.
    Draft,
    /// Changed something in a proposal, and not how things are now.
    Propose,
    /// Put a proposal aside.
    Archive,
    /// Took a proposal up again.
    Reopen,
    /// Gave a version or a proposal another name or other notes.
    Describe,
    /// Said when versions are made by themselves.
    Plan,
    Other,
}

/// What came of one record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum How {
    Created,
    Changed,
    Deleted,
}

/// What something is about, with the name it had then.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct About {
    /// A kind of record, such as `object`, or `version` or `draft`.
    pub kind: String,
    pub id: Id,
    pub name: String,
}

/// Something that was done to a landscape, all at once.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: Id,
    pub landscape: Id,
    /// What the landscape is called now.
    pub within: String,
    /// The revision that the landscape had after it.
    pub revision: u64,
    pub time: i64,
    /// Who did it. Missing if the server did it by itself, such as keeping a version each week.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<Id>,
    /// What they were called then.
    pub name: String,
    /// Whether that's a key, or an assistant that somebody let in.
    pub program: bool,
    pub deed: Done,
    /// What whoever did it called it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Why, if they said so.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// What it's mostly about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<About>,
    /// The proposal that it was done in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<Id>,
    /// How many records it touched, each once. None if that was in a proposal that's deleted by now.
    pub records: usize,
}

/// One field that was changed, or a whole record that came or went.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Single {
    pub kind: String,
    pub id: Id,
    /// What it was called then.
    pub name: String,
    pub how: How,
    /// Missing if all of the record came or went.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub field: String,
    /// What the field is about, such as the object of a place on a diagram.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    /// As people read it: names instead of ids, and without keys and passwords. If it's long, neither this nor `after` is there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<Value>,
}

/// How many records of a kind were touched. One that was touched by two changes counts twice.
#[derive(Clone, Debug, Default, PartialEq, Serialize, JsonSchema)]
pub struct Counted {
    pub kind: String,
    pub created: u64,
    pub changed: u64,
    pub deleted: u64,
}

/// How often something of one kind was done.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
pub struct Often {
    pub deed: Done,
    pub count: u64,
}

/// What was done in some days, by what kind of deed it was and by what kind of record was touched.
#[derive(Clone, Debug, Default, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ByType {
    /// The day that it is where the server is.
    pub today: String,
    /// How much people and programs did.
    pub total: u64,
    /// How much the server did by itself. That's in none of the other numbers.
    pub by_itself: u64,
    pub deeds: Vec<Often>,
    /// What was done in proposals isn't in here until they're merged.
    pub kinds: Vec<Counted>,
}

/// How much was done to one record in some days. What was done in proposals isn't in here until they're merged.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Entity {
    pub landscape: Id,
    /// What the landscape is called.
    pub within: String,
    pub kind: String,
    pub id: Id,
    /// What it's called now, or was last.
    pub name: String,
    /// Whether it's still there.
    pub exists: bool,
    /// By how many changes it was made or changed. For a diagram or a flow that's the number that the overview has.
    pub changes: u64,
    /// By how many of these it was made, which can be more than one if it was brought back.
    pub created: u64,
    pub deleted: u64,
    /// When it was touched last.
    pub last: i64,
}

/// Which events. Those that are left out don't matter.
#[derive(Clone, Debug, Default)]
pub struct Wanted {
    pub from: Option<String>,
    pub to: Option<String>,
    pub by: Option<Id>,
    pub deed: Option<Done>,
    /// A record that was touched, or a kind of them.
    pub kind: Option<Kind>,
    pub record: Option<Id>,
}

/// The first and the last moment of some days, from the first to the last of them. They're those of the server, as in the overview.
fn span(from: Option<&str>, to: Option<&str>) -> Result<(i64, i64)> {
    let day = |s: &str| {
        let d = NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().filter(|d| (1970..10_000).contains(&d.year()) && s.len() == 10);
        d.ok_or_else(|| Error::Bad("A day is written like 2027-01-31.".into()))
    };
    let begins = |d: NaiveDate| {
        // where clocks are changed at midnight, a day begins a little later
        let hours = (0..4).filter_map(|h| Local.from_local_datetime(&d.and_hms_opt(h, 0, 0)?).earliest());
        hours.map(|t| t.timestamp_millis()).next().unwrap_or_default()
    };
    let (a, b) = (from.map(day).transpose()?, to.map(day).transpose()?);
    if let (Some(a), Some(b)) = (a, b)
        && a > b
    {
        return Err(Error::Bad("The first day comes after the last one.".into()));
    }
    Ok((a.map_or(i64::MIN, begins), b.and_then(|b| b.checked_add_days(Days::new(1))).map_or(i64::MAX, begins)))
}

/// What a record is called by itself. Nothing if that takes others, as for a connection without a name.
fn own_name(r: &Record) -> String {
    match r {
        Record::Connection(c) => without_secrets(&c.name),
        r => without_secrets(&Model::default().title(r)),
    }
}

fn how(c: &Change) -> How {
    match (&c.before, &c.after) {
        (None, _) => How::Created,
        (_, None) => How::Deleted,
        _ => How::Changed,
    }
}

/// What of a change is noted, besides which records it touched.
struct Told {
    deed: Done,
    label: String,
    reason: String,
    subject: Option<About>,
    draft: Option<Id>,
}

fn told(d: &Delta) -> Told {
    let nothing = Told { deed: Done::Other, label: String::new(), reason: String::new(), subject: None, draft: None };
    let about = |kind: &str, id: &str, name: &str| Some(About { kind: kind.into(), id: id.into(), name: without_secrets(name) });
    if let Some(j) = d.journal.last() {
        return Told {
            deed: serde_json::from_value(Value::String(j.op.clone())).unwrap_or(Done::Other),
            label: j.detail.clone(),
            reason: j.extra.get("reason").and_then(Value::as_str).unwrap_or_default().into(),
            subject: j.subject.as_ref().map(|s| About { kind: s.kind.clone(), id: s.id.clone(), name: s.name.clone() }),
            draft: None,
        };
    }
    match (d.drafts.first(), d.versions.first()) {
        (Some(DraftNews::Changed(x, changes)), _) => Told {
            deed: if changes.is_empty() { Done::Describe } else { Done::Propose },
            subject: about("draft", &x.id, &x.name),
            draft: (!changes.is_empty()).then(|| x.id.clone()),
            ..nothing
        },
        (_, Some(VersionNews::Described { id, name, .. })) => Told { deed: Done::Describe, subject: about("version", id, name), ..nothing },
        _ if d.schedule.is_some() => Told { deed: Done::Plan, ..nothing },
        _ => nothing,
    }
}

fn word<T: Serialize>(v: T) -> String {
    crate::orgs::word(v)
}

/// The number of a change that the id of an event is of, and the landscape.
pub fn event_id(id: &str) -> Result<(&str, u64)> {
    let (l, n) = id.rsplit_once('-').ok_or(Error::NotFound)?;
    // written only one way, so that there are no two ids for the same
    let seq: u64 = n.parse().map_err(|_| Error::NotFound)?;
    if n == seq.to_string() && i64::try_from(seq).is_ok() { Ok((l, seq)) } else { Err(Error::NotFound) }
}

/// The columns of an event. The landscape is the first thing that's asked for with it.
const EVENT: &str = "SELECT d.landscape, l.name, d.seq, d.time, d.user, d.name, COALESCE(n.program, 0), d.deed, d.label, d.reason, d.subject, d.draft,
    (SELECT count(*) FROM touched t WHERE t.landscape = d.landscape AND t.seq = d.seq)
    FROM deeds d JOIN landscapes l ON l.id = d.landscape LEFT JOIN names n ON n.id = d.user WHERE d.landscape = ?1";

fn event(r: &Row) -> rusqlite::Result<Event> {
    let (landscape, seq): (Id, i64) = (r.get(0)?, r.get(2)?);
    let subject: Option<String> = r.get(10)?;
    Ok(Event {
        id: format!("{landscape}-{seq}"), landscape, within: r.get(1)?, revision: seq as u64, time: r.get(3)?, user: r.get(4)?, name: r.get(5)?, program: r.get(6)?,
        deed: crate::orgs::read(r.get(7)?)?, label: r.get(8)?, reason: r.get(9)?, subject: subject.and_then(|s| serde_json::from_str(&s).ok()), draft: r.get(11)?,
        records: r.get::<_, i64>(12)? as usize,
    })
}

impl Service {
    /// Notes the changes that weren't noted yet, each once, in the order they were made.
    fn note_deeds(&self, landscape: &str) -> Result<()> {
        loop {
            let done = self.store.all(|t| {
                let at: i64 = t.query_row("SELECT COALESCE(max(seq), 0) FROM deeds WHERE landscape = ?", [landscape], |r| r.get(0))?;
                let mut q = t.prepare_cached("SELECT seq, user, time, delta FROM changes WHERE landscape = ? AND seq > ? ORDER BY seq LIMIT 200")?;
                let rows = q.query_map(params![landscape, at], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, i64>(2)?, r.get::<_, String>(3)?)))?;
                let mut n = 0;
                for r in rows {
                    let (seq, user, time, delta) = r?;
                    n += 1;
                    note(t, landscape, seq, user, time, &serde_json::from_str(&delta)?)?;
                }
                Ok(n < 200)
            })?;
            if done {
                return Ok(());
            }
        }
    }

    /// The last events of the landscapes that somebody may look at, or of one of them, the latest first. `before` is the time, the landscape and the
    /// number of one that they come before. There are `most` at most.
    pub fn events(&self, organization: &str, user: &str, one: Option<&str>, w: &Wanted, before: Option<(i64, Id, u64)>, most: usize) -> Result<Vec<Event>> {
        let (from, to) = span(w.from.as_deref(), w.to.as_deref())?;
        let (time, landscape, seq) = before.unwrap_or((i64::MAX, String::new(), 0));
        let mut out: Vec<Event> = vec![];
        for l in self.seen_landscapes(organization, user, one)? {
            self.note_deeds(&l.id)?;
            let db = self.store.db();
            if !still(&db, &l.id, user)? {
                continue;
            }
            let q = format!("{EVENT} AND d.time >= ?2 AND d.time < ?3 AND (d.time, d.landscape, d.seq) < (?4, ?5, ?6) AND (?7 IS NULL OR d.user = ?7) AND (?8 IS NULL OR d.deed = ?8)
                AND (?9 IS NULL AND ?10 IS NULL OR EXISTS (SELECT 1 FROM touched t WHERE t.landscape = d.landscape AND t.seq = d.seq AND (?9 IS NULL OR t.kind = ?9) AND (?10 IS NULL OR t.record = ?10)))
                ORDER BY d.time DESC, d.seq DESC LIMIT ?11");
            let mut q = db.prepare_cached(&q)?;
            let rows = q.query_map(params![l.id, from, to, time, landscape, seq as i64, w.by, w.deed.map(word), w.kind.map(word), w.record, most as i64], event)?;
            out.extend(rows.collect::<rusqlite::Result<Vec<_>>>()?);
        }
        out.sort_by(|a, b| (b.time, &b.landscape, b.revision).cmp(&(a.time, &a.landscape, a.revision)));
        out.truncate(most);
        Ok(out)
    }

    /// One event, with how many records of each kind it touched.
    pub fn event(&self, landscape: &str, user: &str, seq: u64) -> Result<(Event, Vec<Counted>)> {
        caller(&self.store.db(), landscape, user)?.check(Right::Browse)?;
        self.note_deeds(landscape)?;
        let db = self.store.db();
        caller(&db, landscape, user)?.check(Right::Browse)?;
        let e = db.query_row(&format!("{EVENT} AND d.seq = ?2"), params![landscape, seq as i64], event).optional()?.ok_or(Error::NotFound)?;
        let mut q = db.prepare_cached("SELECT kind, how, count(*) FROM touched WHERE landscape = ? AND seq = ? GROUP BY kind, how")?;
        let rows = q.query_map(params![landscape, seq as i64], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok((e, counted(rows)?))
    }

    /// What was changed one by one. Of a proposal that's deleted there's nothing, as nobody sees what was in it any more.
    pub fn singles(&self, landscape: &str, user: &str, seq: u64) -> Result<Vec<Single>> {
        let (e, _) = self.event(landscape, user, seq)?;
        if e.records == 0 {
            return Ok(vec![]);
        }
        let delta: String = self.store.db().query_row("SELECT delta FROM changes WHERE landscape = ? AND seq = ?", params![landscape, seq as i64], |r| r.get(0)).optional()?.ok_or(Error::NotFound)?;
        let d: Delta = serde_json::from_str(&delta)?;
        // a large one isn't told whole in the journal, and what's in a proposal not at all
        let whole = e.draft.is_none() && d.journal.iter().any(|j| !j.changes.is_empty()) && !d.journal.iter().any(|j| j.extra.contains_key("more"));
        let (changes, fields): (Vec<Change>, Vec<FieldChange>) = if whole {
            (d.changes, d.journal.into_iter().flat_map(|j| j.changes).collect())
        } else {
            let (before, _) = self.store.landscape_at(landscape, seq.checked_sub(1).ok_or(Error::NotFound)?)?;
            let mut after = before.clone();
            d.apply(&mut after).map_err(|x| Error::Broken(format!("the change {seq} of {landscape} doesn't fit: {x}")))?;
            let mut all: Vec<(Vec<Change>, Model, Model)> = vec![(d.changes, before.model, after.model)];
            for n in d.drafts {
                let DraftNews::Changed(x, changes) = n else { continue };
                let of = |l: &[excalidraw_rs::architecture::Draft]| l.iter().find(|y| y.id == x.id).map(|y| y.model.clone()).unwrap_or_default();
                all.push((changes, of(&before.drafts), of(&after.drafts)));
            }
            let mut out = (vec![], vec![]);
            for (changes, a, b) in all {
                let set = ChangeSet { revision: 0, changes };
                out.1.extend(history::told(&a, &b, &set));
                out.0.extend(set.changes);
            }
            out
        };
        let hows: HashMap<(String, &Id), How> = changes.iter().map(|c| ((word(c.kind), &c.id), how(c))).collect();
        Ok(fields.into_iter().map(|f| {
            let how = hows.get(&(f.subject.kind.clone(), &f.subject.id)).copied().unwrap_or(How::Changed);
            let of = f.extra.get("of").and_then(Value::as_str).map(Into::into);
            Single { kind: f.subject.kind, id: f.subject.id, name: f.subject.name, how, field: f.field, of, before: f.before, after: f.after }
        }).collect())
    }

    /// How much was done in some days, in the landscapes that somebody may look at or in one of them.
    pub fn deeds_by_type(&self, organization: &str, user: &str, one: Option<&str>, w: &Wanted) -> Result<ByType> {
        let (from, to) = span(w.from.as_deref(), w.to.as_deref())?;
        let mut deeds: BTreeMap<Done, u64> = BTreeMap::new();
        let today = NaiveDate::from_ymd_opt(1970, 1, 1).and_then(|d| d.checked_add_days(Days::new(day_of(self.now()).max(0) as u64)));
        let mut out = ByType { today: today.map(|d| d.to_string()).unwrap_or_default(), ..Default::default() };
        let mut kinds = vec![];
        for l in self.seen_landscapes(organization, user, one)? {
            self.note_deeds(&l.id)?;
            let db = self.store.db();
            if !still(&db, &l.id, user)? {
                continue;
            }
            let mut q = db.prepare_cached("SELECT deed, user IS NULL, count(*) FROM deeds WHERE landscape = ? AND time >= ? AND time < ? GROUP BY 1, 2")?;
            for r in q.query_map(params![l.id, from, to], |r| Ok((crate::orgs::read::<Done>(r.get(0)?)?, r.get::<_, bool>(1)?, r.get::<_, i64>(2)? as u64)))? {
                let (deed, itself, n) = r?;
                if itself {
                    out.by_itself += n;
                } else {
                    out.total += n;
                    *deeds.entry(deed).or_default() += n;
                }
            }
            let q = "SELECT t.kind, t.how, count(*) FROM deeds d JOIN touched t ON t.landscape = d.landscape AND t.seq = d.seq
                WHERE d.landscape = ? AND d.time >= ? AND d.time < ? AND d.user IS NOT NULL AND t.draft = '' GROUP BY t.kind, t.how";
            let mut q = db.prepare_cached(q)?;
            kinds.extend(q.query_map(params![l.id, from, to], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<Vec<_>>>()?);
        }
        out.deeds = deeds.into_iter().map(|(deed, count)| Often { deed, count }).collect();
        out.kinds = counted(kinds)?;
        Ok(out)
    }

    /// How much was done to each record in some days. As in the overview, what the server did by itself isn't counted.
    pub fn deeds_by_entity(&self, organization: &str, user: &str, one: Option<&str>, w: &Wanted) -> Result<Vec<Entity>> {
        let (from, to) = span(w.from.as_deref(), w.to.as_deref())?;
        let mut out = vec![];
        for l in self.seen_landscapes(organization, user, one)? {
            self.note_deeds(&l.id)?;
            let rows: Vec<(String, Id, String, How, i64, i64)> = {
                let db = self.store.db();
                if !still(&db, &l.id, user)? {
                    continue;
                }
                // the name is the one of the last change of each group
                let q = "WITH g AS (SELECT t.kind AS kind, t.record AS record, t.how AS how, count(*) AS n, max(d.time) AS time, max(d.seq) AS seq FROM deeds d JOIN touched t ON t.landscape = d.landscape AND t.seq = d.seq
                    WHERE d.landscape = ?1 AND d.time >= ?2 AND d.time < ?3 AND d.user IS NOT NULL AND t.draft = '' AND (?4 IS NULL OR t.kind = ?4) AND (?5 IS NULL OR t.record = ?5)
                    GROUP BY t.kind, t.record, t.how) SELECT g.kind, g.record, t.name, g.how, g.n, g.time, g.seq FROM g
                    JOIN touched t ON t.landscape = ?1 AND t.seq = g.seq AND t.draft = '' AND t.kind = g.kind AND t.record = g.record ORDER BY g.seq, g.kind, g.record, g.how";
                let mut q = db.prepare_cached(q)?;
                q.query_map(params![l.id, from, to, w.kind.map(word), w.record], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, crate::orgs::read(r.get(3)?)?, r.get(4)?, r.get(5)?))
                })?.collect::<rusqlite::Result<_>>()?
            };
            let mut all: BTreeMap<(String, Id), Entity> = BTreeMap::new();
            for (kind, id, name, how, n, last) in rows {
                let e = all.entry((kind.clone(), id.clone())).or_insert_with(|| Entity {
                    landscape: l.id.clone(), within: l.name.clone(), kind, id, name: String::new(), exists: false, changes: 0, created: 0, deleted: 0, last: 0,
                });
                match how {
                    How::Deleted => e.deleted += n as u64,
                    How::Created => (e.changes, e.created) = (e.changes + n as u64, e.created + n as u64),
                    How::Changed => e.changes += n as u64,
                }
                e.last = e.last.max(last);
                if !name.is_empty() {
                    e.name = name;
                }
            }
            let named = self.hub.look(&l.id, |x| {
                let m = &x.project().model;
                for e in all.values_mut() {
                    if let Some(r) = history::kind_from(&e.kind).and_then(|k| m.get(k, &e.id)) {
                        (e.name, e.exists) = (m.title(&r), true);
                    }
                }
            });
            match named {
                Ok(()) => out.extend(all.into_values()),
                // it was deleted just now
                Err(Error::NotFound) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(out)
    }
}

/// Whether somebody may still look at a landscape, now that something is about to be read from it.
fn still(db: &Connection, landscape: &str, user: &str) -> Result<bool> {
    match caller(db, landscape, user) {
        Ok(_) => Ok(true),
        Err(Error::NotFound) => Ok(false),
        Err(e) => Err(e),
    }
}

fn counted(rows: Vec<(String, String, i64)>) -> Result<Vec<Counted>> {
    let mut all: BTreeMap<String, Counted> = BTreeMap::new();
    for (kind, how, n) in rows {
        let c = all.entry(kind.clone()).or_insert_with(|| Counted { kind, ..Default::default() });
        *match serde_json::from_value(Value::String(how))? {
            How::Created => &mut c.created,
            How::Changed => &mut c.changed,
            How::Deleted => &mut c.deleted,
        } += n as u64;
    }
    Ok(all.into_values().collect())
}

fn note(t: &Connection, landscape: &str, seq: i64, user: Option<String>, time: i64, d: &Delta) -> Result<()> {
    use excalidraw_rs::architecture::review::{Told as Seen, told_to};
    // of what only its maker sees nobody else reads here
    let seen = told_to(d, None);
    let d = if let Seen::Some(d) = &seen { d } else { d };
    let user = user.filter(|_| !d.is_empty());
    let x = told(d);
    // what the server does in somebody's name has it in the journal
    let name = Some(&d.author).filter(|a| !a.is_empty()).or(d.journal.last().map(|j| &j.author)).cloned().unwrap_or_default();
    let subject = x.subject.map(|s| serde_json::to_string(&s)).transpose()?;
    let q = "INSERT INTO deeds (landscape, seq, time, user, name, deed, label, reason, subject, draft) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";
    t.prepare_cached(q)?.execute(params![landscape, seq, time, user, name, word(x.deed), x.label, x.reason, subject, x.draft])?;
    let names: HashMap<(&str, &str), &str> = d.journal.iter().flat_map(|j| &j.changes).map(|f| ((f.subject.kind.as_str(), f.subject.id.as_str()), f.subject.name.as_str())).collect();
    let mut q = t.prepare_cached("INSERT INTO touched (landscape, seq, draft, kind, record, name, how) VALUES (?, ?, ?, ?, ?, ?, ?)")?;
    let mut put = |draft: &str, l: &[Change]| -> Result<()> {
        for c in l {
            let kind = word(c.kind);
            let name = names.get(&(kind.as_str(), c.id.as_str())).map(|n| n.to_string());
            let name = name.or_else(|| c.after.as_ref().or(c.before.as_ref()).map(own_name)).unwrap_or_default();
            q.execute(params![landscape, seq, draft, kind, c.id, name, word(how(c))])?;
        }
        Ok(())
    };
    put("", &d.changes)?;
    for n in &d.drafts {
        match n {
            DraftNews::Changed(x, changes) => put(&x.id, changes)?,
            DraftNews::Gone(id) => drop(t.execute("DELETE FROM touched WHERE landscape = ? AND draft = ?", params![landscape, id])?),
            DraftNews::New(..) => {}
        }
    }
    Ok(())
}
