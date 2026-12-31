//! What happened, as a mail each week, every other week or each month: for a person, or for all people of a team. It has nothing that its reader may not
//! look at at that moment, leaves out what's empty, and isn't sent if all of it is. Each has an address to end it with, for whoever got it, that needs
//! nobody to sign in and does nothing by being opened. `docs/architecture/releases-and-reviews.md` says what's in it.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::keys::people_only;
use crate::mail::{self, Mail};
use crate::orgs::{caller, role};
use crate::policy::Role;
use crate::sql::{Connection, OptionalExtension, params};
use crate::store::project_at;
use crate::{Service, new_id, secret};
use axum::extract::{Path, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::delivery::{Release, ReleaseStatus, called};
use excalidraw_rs::architecture::findings::findings;
use excalidraw_rs::architecture::following::{Followed, News, news};
use excalidraw_rs::architecture::ownership::owners;
use excalidraw_rs::architecture::review::{ProposalState, owners_of};
use excalidraw_rs::architecture::{DecisionStatus, Graph, Id, Model};
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, LazyLock};

/// Either `team` or `user` is there. `last` is the hour that it was looked at for, and `told` until when all was told.
pub const TABLES: &str = "
CREATE TABLE digests (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, team TEXT REFERENCES teams ON DELETE CASCADE,
  user TEXT REFERENCES users ON DELETE CASCADE, rhythm TEXT NOT NULL, day INTEGER NOT NULL, hour INTEGER NOT NULL, zone TEXT NOT NULL, parts TEXT NOT NULL,
  whole INTEGER NOT NULL, active INTEGER NOT NULL, secret TEXT NOT NULL, last INTEGER NOT NULL, told INTEGER NOT NULL, made_by TEXT NOT NULL, created INTEGER NOT NULL
) STRICT;
CREATE INDEX digests_of ON digests (organization);
CREATE TABLE digest_stops (
  digest TEXT NOT NULL REFERENCES digests ON DELETE CASCADE, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE, since INTEGER NOT NULL, PRIMARY KEY (digest, user)
) STRICT;
";

/// How many lines a part has for each landscape. What's beyond that is only counted.
const LINES: usize = 10;
/// How many landscapes are told of.
const LANDSCAPES: usize = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rhythm {
    Weekly,
    /// Every other week, counted from the one in which it was made.
    Fortnightly,
    Monthly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Part {
    Changes,
    Decisions,
    Proposals,
    Tasks,
    Releases,
    Findings,
}

impl Part {
    pub const ALL: [Part; 6] = [Part::Changes, Part::Decisions, Part::Proposals, Part::Tasks, Part::Releases, Part::Findings];

    fn title(self) -> &'static str {
        match self {
            Part::Changes => "What changed",
            Part::Decisions => "Decisions",
            Part::Proposals => "Proposals that wait for a review",
            Part::Tasks => "Tasks that are due",
            Part::Releases => "Releases",
            Part::Findings => "New findings",
        }
    }
}

/// When one is sent, and what's in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Wanted {
    /// Whose it is. Without it it's for whoever asks.
    #[serde(default)]
    pub team: Option<Id>,
    pub rhythm: Rhythm,
    /// From 1 for Monday to 7, or the day of the month. In a shorter month it's the last one.
    pub day: i8,
    pub hour: i8,
    /// Such as `Europe/Berlin`.
    pub zone: String,
    pub parts: Vec<Part>,
    /// All that the reader may look at, and not only what's theirs or followed.
    #[serde(default)]
    pub whole: bool,
}

impl Wanted {
    fn tidy(mut self) -> Result<Wanted> {
        let most = if self.rhythm == Rhythm::Monthly { 31 } else { 7 };
        if !(1..=most).contains(&self.day) || !(0..=23).contains(&self.hour) {
            return Err(Error::Bad("The day or the hour can't be.".into()));
        }
        zone(&self.zone)?;
        self.parts.sort();
        self.parts.dedup();
        if self.parts.is_empty() {
            return Err(Error::Bad("Choose what's in it.".into()));
        }
        Ok(self)
    }

    fn is_day(&self, d: Date, first: Date) -> bool {
        let week = |d: Date| -> i64 { i64::from((d - Date::constant(1970, 1, 5)).get_days()).div_euclid(7) };
        match self.rhythm {
            Rhythm::Monthly => d.day() == self.day.min(d.days_in_month()),
            r => d.weekday().to_monday_one_offset() == self.day && (r == Rhythm::Weekly || (week(d) - week(first)).rem_euclid(2) == 0),
        }
    }

    /// The last hour for one that isn't after `now`, and the first one that is. An hour that's left out when clocks change is the one after it, and of one
    /// that's there twice it's the first.
    pub fn hours(&self, now: i64, first: i64) -> Result<(i64, i64)> {
        let tz = zone(&self.zone)?;
        let odd = |e: jiff::Error| Error::Broken(format!("a time: {e}"));
        let at = |ms: i64| Ok::<_, Error>(Timestamp::from_millisecond(ms).map_err(odd)?.to_zoned_datetime(tz.clone()).date());
        let (today, first) = (at(now)?, at(first)?);
        let ms = |d: Date| Ok::<_, Error>(d.at(self.hour, 0, 0, 0).to_zoned_datetime(tz.clone()).map_err(odd)?.timestamp().as_millisecond());
        let find = |step: i32| -> Result<i64> {
            let mut d = today.checked_sub(step.signum().days()).map_err(odd)?;
            for _ in 0..70 {
                d = d.checked_add(step.days()).map_err(odd)?;
                if self.is_day(d, first) {
                    let t = ms(d)?;
                    if step > 0 && t > now || step < 0 && t <= now {
                        return Ok(t);
                    }
                }
            }
            Err(Error::Broken("there's no such hour".into()))
        };
        Ok((find(-1)?, find(1)?))
    }

    /// About how long one is about.
    fn span(&self) -> i64 {
        const DAY: i64 = 24 * 60 * 60 * 1000;
        match self.rhythm {
            Rhythm::Weekly => 7 * DAY,
            Rhythm::Fortnightly => 14 * DAY,
            Rhythm::Monthly => 30 * DAY,
        }
    }
}

fn zone(name: &str) -> Result<TimeZone> {
    // only names, and not rules that somebody writes
    let fits = ZONES.binary_search_by(|z| z.as_str().cmp(name)).is_ok();
    TimeZone::get(name).ok().filter(|_| fits).ok_or_else(|| Error::Bad("There's no such time zone. They're called as in Europe/Berlin.".into()))
}

/// All that there are, in order.
static ZONES: LazyLock<Vec<String>> = LazyLock::new(|| {
    let mut all: Vec<String> = jiff::tz::db().available().map(|n| n.to_string()).filter(|n| n == "UTC" || n.contains('/') && !n.starts_with("Etc/") && !n.starts_with("posix") && !n.starts_with("right")).collect();
    all.sort();
    all.dedup();
    all
});

/// What's in one, for one reader.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Digest {
    /// The landscapes with something in them: their id and name, and the lines of each part.
    pub landscapes: Vec<(Id, String, Parts)>,
}

/// The parts that have something in them, with their lines.
type Parts = Vec<(Part, Vec<String>)>;

/// What's the same for all readers of a landscape.
struct Seen {
    model: Model,
    news: Vec<News>,
    /// What other kinds of things were changed, such as tags.
    others: usize,
    by: Vec<String>,
    /// What wasn't found before, with what it's about.
    findings: Vec<(String, Vec<Id>)>,
}

/// For one time, whoever reads it.
type Memory = HashMap<(Id, i64), Arc<Seen>>;

/// What of a landscape is of interest to whom it's for.
struct Interest {
    /// Everything.
    all: bool,
    teams: BTreeSet<Id>,
    followed: BTreeSet<(String, Id)>,
}

impl Interest {
    fn object(&self, m: &Model, id: &str) -> bool {
        self.all || self.followed.contains(&("object".into(), id.into())) || m.objects.get(id).is_some_and(|o| owners(m, m.meant(o)).0.iter().any(|t| self.teams.contains(*t)))
    }

    fn news(&self, n: &News) -> bool {
        let what = crate::orgs::word(n.what);
        self.all || n.teams.iter().any(|t| self.teams.contains(t)) || self.followed.contains(&(what, n.item.clone()))
    }
}

fn day(ms: i64, tz: &TimeZone) -> String {
    Timestamp::from_millisecond(ms).map(|t| t.to_zoned_datetime(tz.clone()).strftime("%-d %b").to_string()).unwrap_or_default()
}

fn list(l: &[String]) -> String {
    let l: Vec<String> = l.iter().map(|n| mail::name(n)).collect();
    if l.len() > 5 { format!("{} and {} more", l[..5].join(", "), l.len() - 5) } else { l.join(", ") }
}

/// Lines with as many as there's room for, and how many more there are.
fn cut(mut l: Vec<String>) -> Vec<String> {
    let more = l.len().saturating_sub(LINES);
    l.truncate(LINES);
    if more > 0 {
        l.push(format!("and {more} more"));
    }
    l
}

impl Service {
    fn seen_since(&self, memory: &mut Memory, landscape: &str, from: i64) -> Result<Arc<Seen>> {
        if let Some(s) = memory.get(&(landscape.into(), from)) {
            return Ok(s.clone());
        }
        let model = self.hub.look(landscape, |l| l.project().model.clone())?;
        let (then, by) = {
            let db = self.store.db();
            let seq: Option<i64> = db.query_row("SELECT max(seq) FROM changes WHERE landscape = ? AND time <= ?", params![landscape, from], |r| r.get(0))?;
            // who only did something to a proposal changed nothing of this, and it can be one that nobody else is to know of
            let q = "SELECT n.name FROM changes c JOIN names n ON n.id = c.user WHERE c.landscape = ? AND c.time > ? AND c.delta ->> 'changes' IS NOT NULL GROUP BY n.name ORDER BY count(*) DESC, n.name";
            let by: Vec<String> = db.prepare_cached(q)?.query_map(params![landscape, from], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            // if nothing was done since, it needn't be put together again
            let then = if by.is_empty() { None } else { Some(project_at(&db, landscape, Some(seq.unwrap_or(0) as u64))?.0.model) };
            (then, by)
        };
        let (mut told, mut others, mut found) = (vec![], 0, vec![]);
        if let Some(then) = &then {
            for n in news(&model, &then.changed_in(&model)) {
                if n.what == Followed::Landscape { others += 1 } else { told.push(n) }
            }
            let keys = |m: &Model| findings(m, &Graph::new(m), None).into_iter().filter(|f| f.left.is_none()).collect::<Vec<_>>();
            let before: BTreeSet<String> = keys(then).into_iter().map(|f| f.key).collect();
            found = keys(&model).into_iter().filter(|f| !before.contains(&f.key)).map(|f| (format!("{:?}: {}", f.severity, f.title(&model).plain()), f.objects)).collect();
        }
        let s = Arc::new(Seen { model, news: told, others, by, findings: found });
        memory.insert((landscape.into(), from), s.clone());
        Ok(s)
    }

    /// Puts one together for a reader, about the time from `from` until now. What they may look at is asked right here.
    fn digest_for(&self, memory: &mut Memory, organization: &str, reader: &str, w: &Wanted, from: i64) -> Result<Digest> {
        let (now, tz) = (self.now(), zone(&w.zone)?);
        let mut out = Digest::default();
        let teams: BTreeSet<Id> = match &w.team {
            Some(t) => BTreeSet::from([t.clone()]),
            None => {
                let db = self.store.db();
                let mut q = db.prepare_cached("SELECT m.team FROM team_members m JOIN teams t ON t.id = m.team WHERE m.user = ? AND t.organization = ?")?;
                q.query_map([reader, organization], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
            }
        };
        // whose tasks are told of
        let people: BTreeSet<Id> = match &w.team {
            None => BTreeSet::from([reader.to_string()]),
            Some(t) => self.store.db().prepare_cached("SELECT user FROM team_members WHERE team = ?")?.query_map([t], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?,
        };
        for l in self.landscapes(organization, reader)? {
            if out.landscapes.len() >= LANDSCAPES {
                break;
            }
            let mut i = Interest { all: w.whole, teams: teams.clone(), followed: BTreeSet::new() };
            if w.team.is_none() {
                for f in self.follows(&l.id, reader)?.into_iter().filter(|f| f["stopped"] == false) {
                    let of = |k: &str| f[k].as_str().unwrap_or_default().to_string();
                    i.all |= of("what") == "landscape";
                    i.followed.insert((of("what"), of("item")));
                }
            }
            match self.about_landscape(memory, &l.id, reader, w, &i, &people, (from, now), &tz) {
                Ok(parts) if parts.is_empty() => {}
                Ok(parts) => out.landscapes.push((l.id, l.name, parts)),
                // it was deleted just now
                Err(Error::NotFound) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn about_landscape(&self, memory: &mut Memory, l: &str, reader: &str, w: &Wanted, i: &Interest, people: &BTreeSet<Id>, (from, now): (i64, i64), tz: &TimeZone) -> Result<Parts> {
        let s = self.seen_since(memory, l, from)?;
        let (m, has) = (&s.model, |p: Part| w.parts.contains(&p));
        let mut out: Parts = vec![];
        if has(Part::Changes) {
            let mut lines: Vec<String> = s.news.iter().filter(|n| n.what != Followed::Decision && i.news(n)).map(|n| {
                let path = if n.what == Followed::Object && m.objects.contains_key(&n.item) { m.path_of(&n.item).replace(" / ", ", ") } else { n.name.clone() };
                let what = match n.how {
                    "added" => "new".into(),
                    "removed" => "removed".into(),
                    _ => n.fields.iter().map(|f| spoken(f)).collect::<Vec<_>>().join(", "),
                };
                format!("{}: {what}", mail::said(&path, 100))
            }).collect();
            if i.all && s.others > 0 {
                lines.push(format!("Tags, technologies, teams and the like: {}", s.others));
            }
            let some = !lines.is_empty();
            let mut lines = cut(lines);
            if some && !s.by.is_empty() {
                lines.push(format!("By {}", list(&s.by)));
            }
            out.push((Part::Changes, lines));
        }
        if has(Part::Decisions) {
            // one that's about nothing in particular is for everybody
            let fits = |n: &&News| n.what == Followed::Decision && (i.news(n) || m.decisions.get(&n.item).is_some_and(|d| d.objects.is_empty()));
            let lines = s.news.iter().filter(fits).map(|n| {
                let is = match m.decisions.get(&n.item).map(|d| d.status) {
                    None => "deleted",
                    Some(DecisionStatus::Draft) => "a draft",
                    Some(DecisionStatus::Accepted) => "accepted",
                    Some(DecisionStatus::Rejected) => "rejected",
                    Some(DecisionStatus::Superseded) => "another one took its place",
                    Some(DecisionStatus::Deprecated) => "deprecated",
                };
                format!("{}: {is}", mail::said(&n.name, 120))
            });
            out.push((Part::Decisions, cut(lines.collect())));
        }
        if has(Part::Proposals) {
            let drafts = self.hub.look(l, |x| x.project().drafts.clone())?;
            let (_, all) = self.standings(l, reader)?;
            let mut lines = vec![];
            for x in all.iter().filter(|x| x.state == ProposalState::Ready) {
                let Some(d) = drafts.iter().find(|d| d.id == x.draft) else { continue };
                let asked = x.asked.iter().any(|a| people.contains(&a.user) && !a.answered);
                if i.all || asked || i.followed.contains(&("proposal".into(), d.id.clone())) || owners_of(&d.base, &d.model, m).iter().any(|t| i.teams.contains(t)) {
                    let since = x.ready.map(|r| format!(", since {}", day(r, tz))).unwrap_or_default();
                    let by = if d.author.is_empty() { String::new() } else { format!(", by {}", mail::name(&d.author)) };
                    lines.push(format!("{}{by}{since}{}", mail::said(&d.name, 100), if x.needed > 0 { format!(", {} of {} approvals", x.approvals, x.needed) } else { String::new() }));
                }
            }
            out.push((Part::Proposals, cut(lines)));
        }
        if has(Part::Tasks) {
            let until = Timestamp::from_millisecond(now + w.span()).map(|t| t.to_zoned_datetime(tz.clone()).date().to_string()).unwrap_or_default();
            let mut all: Vec<_> = self.threads(l)?.into_iter().filter(|t| t.resolved.is_none() && t.task.as_ref().is_some_and(|k| k.day.as_ref().is_some_and(|d| *d <= until) && (w.whole || k.to.as_ref().is_some_and(|u| people.contains(u))))).collect();
            all.sort_by_key(excalidraw_rs::architecture::talk::by_day);
            let db = self.store.db();
            let lines = all.iter().map(|t| {
                let k = t.task.clone().unwrap_or_default();
                let text = crate::following::plain(&db, t.messages.first().map_or("", |m| m.text.as_str()))?;
                let on = k.day.as_deref().and_then(|d| d.parse::<Date>().ok()).map(|d| d.strftime("%-d %b").to_string()).unwrap_or_default();
                let whose = if k.name.is_empty() { "nobody's yet".into() } else { mail::name(&k.name) };
                Ok(format!("{on}: {}, about {} ({whose})", mail::said(&text, 100).split_whitespace().collect::<Vec<_>>().join(" "), mail::name(&t.about)))
            }).collect::<Result<Vec<_>>>()?;
            out.push((Part::Tasks, cut(lines)));
        }
        if has(Part::Releases) {
            let mut all: Vec<Release> = self.releases_of(l, None, None, None, 500)?.0;
            all.retain(|r| (r.time > from || r.back.is_some_and(|b| b > from)) && r.time <= now && r.status != ReleaseStatus::Planned && r.objects.iter().any(|o| i.object(m, &o.id)));
            let lines = all.iter().map(|r| {
                let what = list(&r.objects.iter().map(|o| called(m, o)).collect::<Vec<_>>());
                let at = mail::name(&called(m, &r.environment));
                let is = match r.status {
                    ReleaseStatus::Failed => format!("failed in {at}"),
                    ReleaseStatus::TakenBack => format!("was taken back in {at}"),
                    ReleaseStatus::UnderWay => format!("is under way to {at}"),
                    _ => format!("went live in {at}"),
                };
                format!("{} of {what} {is}, {}", mail::version(&r.version), day(r.back.unwrap_or(r.time), tz))
            });
            out.push((Part::Releases, cut(lines.collect())));
        }
        if has(Part::Findings) {
            let lines = s.findings.iter().filter(|f| i.all || f.1.iter().any(|o| i.object(m, o))).map(|f| mail::said(&f.0, 160));
            out.push((Part::Findings, cut(lines.collect())));
        }
        out.retain(|p| !p.1.is_empty());
        Ok(out)
    }

    fn digest_mail(&self, organization: &str, d: &Digest, w: &Wanted, from: i64, end: Option<String>) -> Result<(String, String)> {
        let tz = zone(&w.zone)?;
        let (name, team, at) = {
            let db = self.store.db();
            let name: String = db.query_row("SELECT name FROM organizations WHERE id = ?", [organization], |r| r.get(0))?;
            let team: Option<String> = w.team.as_ref().map(|t| db.query_row("SELECT name FROM teams WHERE id = ?", [t], |r| r.get(0))).transpose()?;
            (mail::name(&name), team.map(|t| mail::name(&t)), self.address_of(&db, organization)?)
        };
        let whose = team.as_ref().map(|t| format!(" for {t}")).unwrap_or_default();
        let subject = format!("What happened in {name}{whose}, {} to {}", day(from, &tz), day(self.now(), &tz));
        let mut text = format!("{subject}\n");
        for (id, name, parts) in &d.landscapes {
            text += &format!("\n== {} ==\n{at}/landscapes/{id}\n", mail::name(name));
            for (p, lines) in parts {
                text += &format!("\n{}\n", p.title());
                lines.iter().for_each(|l| text += &format!("- {l}\n"));
            }
        }
        if d.landscapes.is_empty() {
            text += "\nThere's nothing to tell, so nothing would be sent.\n";
        }
        if let Some(end) = end {
            let why = if team.is_some() { "You get this as you're in this team." } else { "You get this as you asked for it." };
            text += &format!("\n--\n{why} If you don't want it any more, end it here, without signing in:\n{end}\n");
        }
        Ok((subject, text))
    }

    /// Sends those whose hour has come, each once. After a time without the server only the last one is made up for, about all of it.
    pub fn send_digests(&self) -> Result<usize> {
        if !self.has_mail() {
            return Ok(0);
        }
        let all = self.kept_digests(None)?;
        let (mut memory, mut n) = (Memory::new(), 0);
        for k in all.iter().filter(|k| k.active) {
            match self.send_digest(&mut memory, k) {
                Ok(x) => n += x,
                // one that can't be made doesn't keep others from theirs
                Err(e) => eprintln!("the digest {}: {e}", k.id),
            }
        }
        Ok(n)
    }

    fn send_digest(&self, memory: &mut Memory, k: &Kept) -> Result<usize> {
        let now = self.now();
        let (slot, _) = k.wanted.hours(now, k.created)?;
        if slot <= k.last {
            return Ok(0);
        }
        let mut mails = vec![];
        for (user, email) in self.readers(k)? {
            let d = match self.digest_for(memory, &k.organization, &user, &k.wanted, k.told) {
                Ok(d) => d,
                // whoever isn't let in any more, or not from here
                Err(Error::NotFound | Error::NotAllowed(_) | Error::Sso(_) | Error::Place) => continue,
                Err(e) => return Err(e),
            };
            if !d.landscapes.is_empty() {
                let end = self.end_of(k, &user)?;
                let (subject, text) = self.digest_mail(&k.organization, &d, &k.wanted, k.told, Some(end))?;
                let about: Vec<Id> = d.landscapes.into_iter().map(|l| l.0).collect();
                mails.push((user, about, Mail { to: email, subject, text }));
            }
        }
        self.store.all(|t| {
            if t.execute("UPDATE digests SET last = ?, told = ? WHERE id = ? AND last = ? AND active <> 0", params![slot, now, k.id, k.last])? == 0 {
                // somebody changed it just now, or was faster
                return Ok(0);
            }
            let mut n = 0;
            for (user, about, m) in &mails {
                // rights can be taken away while it's put together
                if about.iter().all(|l| caller(t, l, user).is_ok()) {
                    mail::put(t, &format!("digest/{}/{user}/{}/{slot}", k.organization, k.id), m, now)?;
                    n += 1;
                }
            }
            Ok(n)
        })
    }

    /// Who gets one now.
    fn readers(&self, k: &Kept) -> Result<Vec<(Id, String)>> {
        let db = self.store.db();
        let q = "SELECT u.id, u.email FROM users u JOIN members m ON m.user = u.id AND m.organization = ?1 WHERE (u.id = ?2 OR u.id IN (SELECT user FROM team_members WHERE team = ?3))
            AND NOT EXISTS (SELECT 1 FROM digest_stops s WHERE s.digest = ?4 AND s.user = u.id) AND u.email <> '' ORDER BY u.id";
        let all: Vec<(Id, String)> = db.prepare_cached(q)?.query_map(params![k.organization, k.user, k.wanted.team, k.id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        all.into_iter().filter_map(|u| match crate::accounts::is_off(&db, &u.0) {
            Ok(true) => None,
            Ok(false) => Some(Ok(u)),
            Err(e) => Some(Err(e)),
        }).collect()
    }

    /// Where somebody ends one. Only whoever got the mail has it.
    fn end_of(&self, k: &Kept, user: &str) -> Result<String> {
        let at = self.address_of(&self.store.db(), &k.organization)?;
        Ok(format!("{at}/digest/{}/{user}/{}", k.id, word_of(&k.secret, &k.id, user)))
    }

    fn kept_digests(&self, only: Option<&str>) -> Result<Vec<Kept>> {
        let q = "SELECT id, organization, team, user, rhythm, day, hour, zone, parts, whole, active, secret, last, told, created, made_by FROM digests WHERE (?1 IS NULL OR organization = ?1) ORDER BY created, id";
        let db = self.store.db();
        let all: Vec<(Kept, String)> = db.prepare_cached(q)?.query_map([only], |r| {
            let wanted = Wanted { team: r.get(2)?, rhythm: crate::orgs::read(r.get(4)?)?, day: r.get::<_, i64>(5)? as i8, hour: r.get::<_, i64>(6)? as i8, zone: r.get(7)?, parts: vec![], whole: r.get(9)? };
            Ok((Kept { id: r.get(0)?, organization: r.get(1)?, user: r.get(3)?, wanted, active: r.get(10)?, secret: r.get(11)?, last: r.get(12)?, told: r.get(13)?, created: r.get(14)?, made_by: r.get(15)? }, r.get(8)?))
        })?.collect::<rusqlite::Result<_>>()?;
        all.into_iter().map(|(mut k, parts)| {
            k.wanted.parts = serde_json::from_str(&parts)?;
            Ok(k)
        }).collect()
    }

    /// Whether somebody may make, change and look at one: their own, or that of a team they're in or look after.
    fn may_have(&self, t: &Connection, organization: &str, user: &str, team: Option<&str>) -> Result<()> {
        let r = role(t, organization, user)?;
        people_only(t, user, "Only people get mail.")?;
        let Some(team) = team else { return Ok(()) };
        let there: bool = t.query_row("SELECT EXISTS (SELECT 1 FROM teams WHERE id = ? AND organization = ?)", [team, organization], |r| r.get(0))?;
        let is_in: bool = t.query_row("SELECT EXISTS (SELECT 1 FROM team_members WHERE team = ? AND user = ?)", [team, user], |r| r.get(0))?;
        match (there, r == Role::Admin || is_in && r == Role::Editor) {
            (false, _) => Err(Error::NotFound),
            (_, true) => Ok(()),
            _ => Err(Error::NotAllowed("Only admins, and editors who are in the team, look after its digest.".into())),
        }
    }

    pub fn digests(&self, organization: &str, user: &str) -> Result<Value> {
        let r = {
            let db = self.store.db();
            let r = role(&db, organization, user)?;
            people_only(&db, user, "Only people get mail.")?;
            r
        };
        let now = self.now();
        let mut out = vec![];
        for k in self.kept_digests(Some(organization))? {
            let db = self.store.db();
            let name: Option<String> = k.wanted.team.as_ref().map(|t| db.query_row("SELECT name FROM teams WHERE id = ?", [t], |r| r.get(0))).transpose()?;
            let is_in: bool = db.query_row("SELECT EXISTS (SELECT 1 FROM team_members WHERE team = ? AND user = ?)", params![k.wanted.team, user], |r| r.get(0))?;
            // what others have for themselves is nobody's business
            if k.user.as_deref() != Some(user) && !(k.wanted.team.is_some() && (is_in || r == Role::Admin)) {
                continue;
            }
            let stopped: bool = db.query_row("SELECT EXISTS (SELECT 1 FROM digest_stops WHERE digest = ? AND user = ?)", [&k.id, user], |r| r.get(0))?;
            let mut v = json!(k.wanted);
            v["id"] = json!(k.id);
            v["name"] = json!(name);
            v["active"] = json!(k.active);
            v["next"] = json!(k.active.then(|| k.wanted.hours(now, k.created).map(|h| h.1).ok()).flatten());
            v["reading"] = json!((is_in || k.wanted.team.is_none()) && !stopped);
            v["isIn"] = json!(is_in || k.wanted.team.is_none());
            v["mayChange"] = json!(k.wanted.team.is_none() || r == Role::Admin || is_in && r == Role::Editor);
            out.push(v);
        }
        Ok(json!({ "mail": self.has_mail(), "zones": *ZONES, "digests": out }))
    }

    /// Makes one, or changes it if there's one already: each person and each team has one in an organization.
    pub fn set_digest(&self, organization: &str, user: &str, w: Wanted) -> Result<Id> {
        self.may_have(&self.store.db(), organization, user, w.team.as_deref())?;
        if !self.has_mail() {
            return Err(Error::Conflict("This server sends no mail.".into()));
        }
        let (w, now) = (w.tidy()?, self.now());
        self.store.all(|t| {
            self.may_have(t, organization, user, w.team.as_deref())?;
            let own = w.team.is_none().then_some(user);
            let q = "SELECT id, created FROM digests WHERE organization = ?1 AND (?2 IS NOT NULL AND team = ?2 OR ?3 IS NOT NULL AND user = ?3)";
            let there: Option<(Id, i64)> = t.query_row(q, params![organization, w.team, own], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
            // the hour that's just over isn't made up for
            let last = w.hours(now, there.as_ref().map_or(now, |x| x.1))?.0;
            let parts = serde_json::to_string(&w.parts)?;
            if let Some((id, _)) = there {
                // after one was ended it begins anew, and what was meanwhile isn't told
                let q = "UPDATE digests SET rhythm = ?, day = ?, hour = ?, zone = ?, parts = ?, whole = ?, told = CASE WHEN active = 0 THEN ? ELSE told END, active = 1, last = ? WHERE id = ?";
                t.execute(q, params![crate::orgs::word(w.rhythm), i64::from(w.day), i64::from(w.hour), w.zone, parts, w.whole, now, last, id])?;
                return Ok(id);
            }
            let id = new_id();
            let q = "INSERT INTO digests (id, organization, team, user, rhythm, day, hour, zone, parts, whole, active, secret, last, told, made_by, created) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?, ?, ?, ?)";
            t.execute(q, params![id, organization, w.team, own, crate::orgs::word(w.rhythm), i64::from(w.day), i64::from(w.hour), w.zone, parts, w.whole, secret(), last, now, user, now])?;
            Ok(id)
        })
    }

    fn digest(&self, organization: &str, id: &str) -> Result<Kept> {
        self.kept_digests(Some(organization))?.into_iter().find(|k| k.id == id).ok_or(Error::NotFound)
    }

    pub fn delete_digest(&self, organization: &str, user: &str, id: &str) -> Result<()> {
        role(&self.store.db(), organization, user)?;
        let k = self.digest(organization, id)?;
        if k.user.as_deref().is_some_and(|u| u != user) {
            return Err(Error::NotFound);
        }
        self.may_have(&self.store.db(), organization, user, k.wanted.team.as_deref())?;
        self.store.db().execute("DELETE FROM digests WHERE id = ?", [id])?;
        Ok(())
    }

    /// Whether somebody of a team gets its digest.
    pub fn read_digest(&self, organization: &str, user: &str, id: &str, on: bool) -> Result<()> {
        role(&self.store.db(), organization, user)?;
        let k = self.digest(organization, id)?;
        let Some(team) = &k.wanted.team else { return Err(Error::NotFound) };
        let now = self.now();
        self.store.all(|t| {
            if t.query_row("SELECT 1 FROM team_members WHERE team = ? AND user = ?", [team, user], |_| Ok(())).optional()?.is_none() {
                return Err(Error::NotFound);
            }
            stop(t, &k, user, !on, now)
        })
    }

    /// What one would say now, about the time before this.
    pub fn preview_digest(&self, organization: &str, user: &str, w: Wanted) -> Result<(String, String, bool)> {
        self.may_have(&self.store.db(), organization, user, w.team.as_deref())?;
        let w = w.tidy()?;
        let from = self.now() - w.span();
        let d = self.digest_for(&mut Memory::new(), organization, user, &w, from)?;
        let (subject, text) = self.digest_mail(organization, &d, &w, from, None)?;
        Ok((subject, text, d.landscapes.is_empty()))
    }

    /// Sends that to whoever asks, and to nobody else. Once a minute is enough.
    pub fn try_digest(&self, organization: &str, user: &str, w: Wanted) -> Result<()> {
        let (subject, text, _) = self.preview_digest(organization, user, w)?;
        if !self.has_mail() {
            return Err(Error::Conflict("This server sends no mail.".into()));
        }
        let now = self.now();
        self.store.all(|t| {
            let to: String = t.query_row("SELECT email FROM users WHERE id = ?", [user], |r| r.get(0))?;
            let key = format!("digest/{organization}/{user}/test/{}", now.div_euclid(60_000));
            if mail::state(t, &key)?.is_some() {
                return Err(Error::TooMany);
            }
            let text = format!("{text}\n--\nThis is only to try it out. You asked for it just now.\n");
            mail::put(t, &key, &Mail { to, subject: format!("Trying out: {subject}"), text }, now)
        })
    }
}

/// One as it's kept.
struct Kept {
    id: Id,
    organization: Id,
    user: Option<Id>,
    wanted: Wanted,
    active: bool,
    secret: String,
    last: i64,
    told: i64,
    created: i64,
    #[allow(dead_code)]
    made_by: Id,
}

fn word_of(secret: &str, id: &str, user: &str) -> String {
    crate::hex(&crate::hooks::mac(secret.as_bytes(), format!("end {id} {user}").as_bytes()))
}

fn stop(t: &Connection, k: &Kept, user: &str, on: bool, now: i64) -> Result<()> {
    match (&k.wanted.team, on) {
        (None, _) => t.execute("UPDATE digests SET active = ? WHERE id = ?", params![!on, k.id])?,
        (_, true) => t.execute("INSERT OR IGNORE INTO digest_stops (digest, user, since) VALUES (?, ?, ?)", params![k.id, user, now])?,
        (_, false) => t.execute("DELETE FROM digest_stops WHERE digest = ? AND user = ?", [&k.id, user])?,
    };
    if on {
        mail::take_back(t, &format!("digest/{}/{user}/{}/", k.organization, k.id))?;
    }
    Ok(())
}

/// The fields of records as they're said in a mail.
fn spoken(field: &str) -> String {
    match field {
        "placements" => "what's on it".into(),
        "edges" => "which connections are on it".into(),
        "of" => "what it's one of".into(),
        "teams" => "owners".into(),
        "groupParent" | "groups" => "groups".into(),
        "relation" => "kind".into(),
        // two words of a name are told apart by their case
        f => f.chars().fold(String::new(), |s, c| if c.is_ascii_uppercase() { format!("{s} {}", c.to_ascii_lowercase()) } else { format!("{s}{c}") }).chars().take(40).collect(),
    }
}

// ------------------------------------------------------------------------- over HTTP

pub fn api_routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/digests", get(all).put(set))
        .route("/organizations/{o}/digests/preview", post(preview))
        .route("/organizations/{o}/digests/test", post(test))
        .route("/organizations/{o}/digests/{d}", patch(reading).delete(remove))
}

/// Where the address in each mail leads.
pub fn routes() -> Router<App> {
    Router::new().route("/digest/{d}/{u}/{w}", get(ask_end).post(end))
}

async fn all(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(s.digests(&o, &me.user)?))).await
}

async fn set(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(w): Json<Wanted>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!({ "id": s.set_digest(&o, &me.user, w)? })))).await
}

async fn preview(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(w): Json<Wanted>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        let (subject, text, empty) = s.preview_digest(&o, &me.user, w)?;
        Ok(Json(json!({ "subject": subject, "text": text, "empty": empty })))
    }).await
}

async fn test(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(w): Json<Wanted>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.try_digest(&o, &me.user, w)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reading {
    reading: bool,
}

async fn reading(State(s): State<App>, Who(me): Who, Path((o, d)): Path<(String, String)>, Json(n): Json<Reading>) -> Result<StatusCode> {
    let (o, d) = (checked(&o)?, checked(&d)?);
    apart(move || s.read_digest(&o, &me.user, &d, n.reading)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(State(s): State<App>, Who(me): Who, Path((o, d)): Path<(String, String)>) -> Result<StatusCode> {
    let (o, d) = (checked(&o)?, checked(&d)?);
    apart(move || s.delete_digest(&o, &me.user, &d)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The one that an address is about, if the word in it is right.
fn of_address(s: &Service, d: &str, u: &str, w: &str) -> Result<Kept> {
    let k = s.kept_digests(None)?.into_iter().find(|k| k.id == d).ok_or(Error::NotFound)?;
    let is = word_of(&k.secret, d, u);
    let same = is.len() == w.len() && is.bytes().zip(w.bytes()).fold(0, |x, (a, b)| x | (a ^ b)) == 0;
    if same { Ok(k) } else { Err(Error::NotFound) }
}

fn page(status: StatusCode, title: &str, text: &str, more: &str) -> Response {
    let t = format!(
        "<!doctype html>\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width\">\n<meta name=\"robots\" content=\"noindex\">\n<title>{title} · Excalipanel</title>\n\
         <link rel=\"stylesheet\" href=\"/admin/app.css\">\n<link rel=\"icon\" href=\"/admin/icon.svg\">\n<main class=\"alone\">\n<h1>{title}</h1>\n<p>{text}</p>\n{more}</main>\n</html>\n"
    );
    let mut r = (status, t).into_response();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(crate::pages::POLICY));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

fn not_there() -> Response {
    page(StatusCode::NOT_FOUND, "There's nothing here", "This address isn't whole, or what it was about isn't there any more.", "")
}

/// Only asks. Programs that look at addresses in mails end nothing by that.
async fn ask_end(State(s): State<App>, Path((d, u, w)): Path<(String, String, String)>) -> Response {
    let found = apart(move || of_address(&s, &d, &u, &w).map(|k| k.wanted.team.is_some())).await;
    match found {
        Ok(team) => {
            let text = if team { "You won't get the digest of this team any more. Others in it still do." } else { "You won't get your digest any more. You can begin again in the app." };
            page(StatusCode::OK, "End these mails?", text, "<form method=\"post\"><button class=\"main\" type=\"submit\">End them</button></form>\n")
        }
        Err(Error::NotFound) => not_there(),
        Err(e) => e.into_response(),
    }
}

async fn end(State(s): State<App>, Path((d, u, w)): Path<(String, String, String)>) -> Response {
    let done = apart(move || {
        let (k, now) = (of_address(&s, &d, &u, &w)?, s.now());
        s.store.all(|t| {
            // whoever isn't there any more gets none anyway
            match t.query_row("SELECT 1 FROM users WHERE id = ?", [&u], |_| Ok(())).optional()? {
                Some(()) => stop(t, &k, &u, true, now),
                None => Ok(()),
            }
        })
    }).await;
    match done {
        Ok(()) => page(StatusCode::OK, "They've ended", "You don't get these mails any more.", ""),
        Err(Error::NotFound) => not_there(),
        Err(e) => e.into_response(),
    }
}

