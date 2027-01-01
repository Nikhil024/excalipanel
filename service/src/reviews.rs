//! Proposals while people look at them: which are ready, what was said about them, who's asked, and what a landscape asks for before anything changes
//! in it. All of it is kept beside the landscape, as older apps know a proposal only as open, merged or put aside. How it stands with one is worked
//! out by `architecture::review`, the same as in the app. `docs/architecture/releases-and-reviews.md` says what's promised.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::following::{Tidings, tell};
use crate::keys::{hears, is_key, people_only};
use crate::orgs::{Caller, caller, read, word};
use crate::policy::{Right, Role};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id, request};
use axum::extract::{Path, State};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use excalidraw_rs::architecture::review::{MOST_APPROVALS, OwnersSay, ProposalState, Review, Reviewer, Rules, Standing, Verdict, owners_of, private_to};
use excalidraw_rs::architecture::shared::{Deed, Delta, DraftNews, Request};
use excalidraw_rs::architecture::{Draft, DraftStatus, Id, Model, Project};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// `proposals` has a row for each that anything is known of. `state` is the last one that others were told.
pub const TABLES: &str = "
CREATE TABLE proposals (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, draft TEXT NOT NULL, state TEXT NOT NULL, ready INTEGER, again INTEGER,
  created INTEGER NOT NULL, PRIMARY KEY (landscape, draft)
) STRICT;
CREATE TABLE proposal_makers (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, draft TEXT NOT NULL, user TEXT NOT NULL REFERENCES users, since INTEGER NOT NULL,
  PRIMARY KEY (landscape, draft, user)
) STRICT;
CREATE TABLE reviewers (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, draft TEXT NOT NULL, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
  by TEXT NOT NULL, created INTEGER NOT NULL, PRIMARY KEY (landscape, draft, user)
) STRICT;
CREATE TABLE reviews (
  id TEXT PRIMARY KEY, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, draft TEXT NOT NULL, user TEXT NOT NULL REFERENCES users,
  verdict TEXT NOT NULL, text TEXT NOT NULL, time INTEGER NOT NULL, revision INTEGER NOT NULL
) STRICT;
CREATE INDEX reviews_of ON reviews (landscape, draft, time);
CREATE TABLE landscape_rules (
  landscape TEXT PRIMARY KEY REFERENCES landscapes ON DELETE CASCADE, approvals INTEGER NOT NULL, owners INTEGER NOT NULL, by TEXT NOT NULL, changed INTEGER NOT NULL
) STRICT;
";

const LONGEST: usize = 10_000;
/// How much can be said about one proposal, and how many can be asked to look at it.
const MOST_REVIEWS: i64 = 500;
const MOST_ASKED: i64 = 20;
const ONLY_PROPOSALS: &str = "This landscape is only changed by proposals. Start one, change it there, and merge it.";

#[derive(Clone, Debug, Deserialize)]
pub struct NewReview {
    /// Made by whoever asks, so that asking again doesn't say it twice.
    pub id: Id,
    #[serde(default)]
    pub verdict: Verdict,
    #[serde(default)]
    pub text: String,
    /// The revision of the proposal that was looked at.
    pub revision: u64,
}

pub fn rules_of(db: &Connection, landscape: &str) -> Result<Rules> {
    let q = "SELECT approvals, owners FROM landscape_rules WHERE landscape = ?";
    let r = db.prepare_cached(q)?.query_row([landscape], |r| Ok(Rules { only_proposals: true, approvals: r.get::<_, i64>(0)?.clamp(0, MOST_APPROVALS.into()) as u8, owners: r.get(1)? })).optional()?;
    Ok(r.unwrap_or_default())
}

/// Who that is as a person: what an assistant does is done by whoever let it in.
fn person(db: &Connection, user: &str) -> Result<Id> {
    Ok(hears(db, user)?.unwrap_or_else(|| user.into()))
}

/// What's kept of the proposals of a landscape, or of one of them.
#[derive(Default)]
struct Kept {
    rows: BTreeMap<Id, (Option<i64>, Option<i64>)>,
    makers: BTreeMap<Id, Vec<Id>>,
    asked: BTreeMap<Id, Vec<Reviewer>>,
    reviews: BTreeMap<Id, Vec<Review>>,
}

fn kept(db: &Connection, landscape: &str, only: Option<&str>) -> Result<Kept> {
    let mut k = Kept::default();
    let p = params![landscape, only];
    let mut q = db.prepare_cached("SELECT draft, ready, again FROM proposals WHERE landscape = ?1 AND (?2 IS NULL OR draft = ?2)")?;
    for r in q.query_map(p, |r| Ok((r.get::<_, Id>(0)?, (r.get(1)?, r.get(2)?))))? {
        let (d, x) = r?;
        k.rows.insert(d, x);
    }
    let mut q = db.prepare_cached("SELECT draft, user FROM proposal_makers WHERE landscape = ?1 AND (?2 IS NULL OR draft = ?2) ORDER BY since, user")?;
    for r in q.query_map(p, |r| Ok((r.get::<_, Id>(0)?, r.get::<_, Id>(1)?)))? {
        let (d, u) = r?;
        k.makers.entry(d).or_default().push(u);
    }
    let mut q = db.prepare_cached("SELECT a.draft, a.user, n.name FROM reviewers a JOIN names n ON n.id = a.user WHERE a.landscape = ?1 AND (?2 IS NULL OR a.draft = ?2) ORDER BY a.created, a.user")?;
    for r in q.query_map(p, |r| Ok((r.get::<_, Id>(0)?, Reviewer { user: r.get(1)?, name: r.get(2)?, answered: false })))? {
        let (d, u) = r?;
        k.asked.entry(d).or_default().push(u);
    }
    let q = "SELECT r.draft, r.id, r.user, n.name, n.program, r.verdict, r.text, r.time, r.revision FROM reviews r JOIN names n ON n.id = r.user
        WHERE r.landscape = ?1 AND (?2 IS NULL OR r.draft = ?2) ORDER BY r.time, r.rowid";
    let mut q = db.prepare_cached(q)?;
    for r in q.query_map(p, |r| {
        Ok((r.get::<_, Id>(0)?, Review {
            id: r.get(1)?, user: r.get(2)?, name: r.get(3)?, program: r.get(4)?, gone: false, verdict: read(r.get(5)?)?, text: r.get(6)?, time: r.get(7)?, revision: r.get::<_, i64>(8)? as u64, counts: false,
        }))
    })? {
        let (d, x) = r?;
        k.reviews.entry(d).or_default().push(x);
    }
    Ok(k)
}

/// How it stands with a proposal, from what's kept of it. `m` is how the landscape is now.
fn standing(db: &Connection, landscape: &str, k: &mut Kept, (m, d): (&Model, &Draft), rules: &Rules) -> Result<Standing> {
    let (ready, again) = k.rows.get(&d.id).copied().unwrap_or_default();
    let mut makers = k.makers.remove(&d.id).unwrap_or_default();
    if makers.is_empty() && (!d.author.is_empty() || !d.contributors.is_empty()) {
        // it's older than any of this, so there are only names
        let q = "SELECT u.id, u.name FROM landscapes l JOIN members m ON m.organization = l.organization JOIN users u ON u.id = m.user WHERE l.id = ?";
        let all: Vec<(Id, String)> = db.prepare_cached(q)?.query_map([landscape], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        makers = all.into_iter().filter(|u| u.1 == d.author || d.contributors.contains(&u.1)).map(|u| u.0).collect();
    }
    // what a key does is done by whoever made it, so they don't approve it either
    for m in makers.clone() {
        let by: Option<Id> = db.prepare_cached("SELECT made_by FROM keys WHERE id = ?")?.query_row([&m], |r| r.get(0)).optional()?;
        makers.extend(by.filter(|b| !makers.contains(b)));
    }
    let mut reviews = k.reviews.remove(&d.id).unwrap_or_default();
    let mut there: BTreeMap<Id, bool> = BTreeMap::new();
    for r in reviews.iter_mut().filter(|r| !r.program) {
        let here = match there.get(&r.user) {
            Some(h) => *h,
            None => !matches!(crate::orgs::caller(db, landscape, &r.user), Err(Error::NotFound)) && !crate::accounts::is_off(db, &r.user)?,
        };
        there.insert(r.user.clone(), here);
        r.gone = !here;
    }
    let mut owners = vec![];
    if rules.owners && d.status == DraftStatus::InProgress {
        let said = excalidraw_rs::architecture::review::voices(&reviews, &makers, d.revision).0;
        for team in owners_of(&d.base, &d.model, m) {
            // one that's only a name here has nobody who could say anything, and so has one that everybody left
            let q = "SELECT x.name, t.user FROM landscapes l JOIN teams x ON x.organization = l.organization JOIN team_members t ON t.team = x.id WHERE l.id = ? AND x.id = ?";
            let people: Vec<(String, Id)> = db.prepare_cached(q)?.query_map([landscape, team.as_str()], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
            if let Some((name, _)) = people.first() {
                let fine = people.iter().any(|p| said.contains(&p.1) || makers.contains(&p.1));
                owners.push(OwnersSay { team, name: name.clone(), fine });
            }
        }
    }
    let s = Standing { draft: d.id.clone(), private: private_to(d).is_some(), makers, ready, again, asked: k.asked.remove(&d.id).unwrap_or_default(), owners, reviews, ..Default::default() };
    Ok(s.settled(d, rules))
}

pub fn one(db: &Connection, landscape: &str, m: &Model, d: &Draft) -> Result<Standing> {
    standing(db, landscape, &mut kept(db, landscape, Some(&d.id))?, (m, d), &rules_of(db, landscape)?)
}

/// Whether a change may be made as the landscape has its rules. It goes by what came of it, and not by what was asked for, so it's the same for
/// everything that changes a model: the app, the API, assistants, imports and going back. Only people who are admins get around it, with a reason that's
/// written into the log along with the change.
pub(crate) fn fits(db: &Connection, landscape: &str, c: &Caller, deed: &Deed, (before, _): (&Project, &Project), d: &Delta) -> Result<()> {
    let rules = rules_of(db, landscape)?;
    if !rules.only_proposals || d.changes.is_empty() {
        return Ok(());
    }
    let held = match deed {
        Deed::Merge { draft, .. } => match before.drafts.iter().find(|x| x.id == *draft) {
            Some(d) => one(db, landscape, &before.model, d)?.held.map(|h| format!("This can't be merged yet. {h}")),
            None => return Err(Error::NotFound),
        },
        _ => Some(ONLY_PROPOSALS.into()),
    };
    let Some(held) = held else { return Ok(()) };
    if c.role != Role::Admin || is_key(db, &c.user)? {
        return Err(Error::NotAllowed(held));
    }
    let reason = request::now().and_then(|r| r.around.get().cloned()).map(|r| r.trim().chars().take(200).collect::<String>()).filter(|r| !r.is_empty());
    let Some(reason) = reason else { return Err(Error::NotAllowed(format!("{held} As an admin you can do it anyway, if you say why."))) };
    request::note(|n| n.around = Some(reason));
    Ok(())
}

/// What programs are told of a proposal.
fn record(d: &Draft, s: &Standing) -> Map<String, Value> {
    let v = json!({
        "id": d.id, "name": d.name, "description": d.description, "author": d.author, "contributors": d.contributors, "revision": d.revision, "state": s.state, "approvals": s.approvals, "needed": s.needed,
    });
    if let Value::Object(m) = v { m } else { Map::new() }
}

/// Works out how it stands with a proposal now, and tells of it if that's another state than before.
fn settle(t: &Connection, landscape: &str, (m, d): (&Model, &Draft), by: Option<&str>, now: i64) -> Result<Standing> {
    let s = one(t, landscape, m, d)?;
    if s.private {
        return Ok(s);
    }
    let was: Option<String> = t.query_row("SELECT state FROM proposals WHERE landscape = ? AND draft = ?", [landscape, &d.id], |r| r.get(0)).optional()?;
    let is = word(s.state);
    if was.as_deref() == Some(is.as_str()) {
        return Ok(s);
    }
    let q = "INSERT INTO proposals (landscape, draft, state, created) VALUES (?, ?, ?, ?) ON CONFLICT (landscape, draft) DO UPDATE SET state = excluded.state";
    t.execute(q, params![landscape, d.id, is, now])?;
    let before = was.map(|w| Map::from_iter([("state".to_string(), json!(w))]));
    let how = if before.is_some() { "changed" } else { "created" };
    crate::hooks::tell(t, landscape, by, ("proposal", how), &d.id, &d.name, record(d, &s), before, now)?;
    let kind = match s.state {
        ProposalState::Ready => "proposal-ready",
        ProposalState::Merged => "proposal-merged",
        ProposalState::Closed => "proposal-closed",
        // of these two the makers hear along with what was said
        _ => return Ok(s),
    };
    let said: BTreeSet<Id> = s.reviews.iter().map(|r| r.user.clone()).chain(s.asked.iter().map(|a| a.user.clone())).collect();
    let to: Vec<Id> = s.makers.iter().cloned().chain(said).chain(crate::following::followers(t, landscape, "proposal", &d.id)?).collect();
    tell(t, &Tidings { landscape, kind, what: "proposal", item: &d.id, name: &d.name, text: "" }, to, by, now)?;
    Ok(s)
}

/// Notes what a change did to proposals, along with it: who worked on them, and that some were opened again, merged or deleted.
pub(crate) fn after(t: &Connection, landscape: &str, user: Option<&str>, d: &Delta, p: &Project) -> Result<()> {
    if d.drafts.is_empty() {
        return Ok(());
    }
    let who = user.map(|u| person(t, u)).transpose()?;
    let made = |draft: &str| -> Result<()> {
        if let Some(u) = &who {
            t.execute("INSERT OR IGNORE INTO proposal_makers (landscape, draft, user, since) VALUES (?, ?, ?, ?)", params![landscape, draft, u, d.time])?;
        }
        Ok(())
    };
    for n in &d.drafts {
        let id = match n {
            DraftNews::New(x, _) => {
                // whatever once had the same id is another one
                forget(t, landscape, &x.id)?;
                made(&x.id)?;
                &x.id
            }
            DraftNews::Changed(x, changes) => {
                if !changes.is_empty() {
                    made(&x.id)?;
                }
                &x.id
            }
            DraftNews::Gone(id) => {
                let was = forget(t, landscape, id)?;
                if let Some(name) = was {
                    crate::hooks::tell(t, landscape, user, ("proposal", "deleted"), id, "", Map::from_iter([("id".to_string(), json!(id)), ("state".to_string(), json!(name))]), None, d.time)?;
                }
                continue;
            }
        };
        let Some(x) = p.drafts.iter().find(|x| x.id == *id) else { continue };
        let was: Option<String> = t.query_row("SELECT state FROM proposals WHERE landscape = ? AND draft = ?", params![landscape, id], |r| r.get(0)).optional()?;
        if was.as_deref() == Some("closed") && x.status == DraftStatus::InProgress {
            t.execute("UPDATE proposals SET ready = NULL, again = ? WHERE landscape = ? AND draft = ?", params![d.time, landscape, id])?;
        }
        settle(t, landscape, (&p.model, x), user, d.time)?;
    }
    Ok(())
}

/// Forgets all of one. Gives the state that others knew it in, if they knew of it.
fn forget(t: &Connection, landscape: &str, draft: &str) -> Result<Option<String>> {
    let was = t.query_row("SELECT state FROM proposals WHERE landscape = ? AND draft = ?", [landscape, draft], |r| r.get(0)).optional()?;
    for table in ["proposals", "proposal_makers", "reviewers", "reviews"] {
        t.execute(&format!("DELETE FROM {table} WHERE landscape = ? AND draft = ?"), [landscape, draft])?;
    }
    // nobody has to look at it any more
    t.execute("DELETE FROM tidings WHERE landscape = ? AND kind = 'review-asked' AND item = ? AND seen IS NULL", [landscape, draft])?;
    Ok(was)
}

/// The makers of proposals that came with a landscape are whoever brought it.
pub(crate) fn arrived(t: &Connection, landscape: &str, user: &str, p: &Project, now: i64) -> Result<()> {
    for d in &p.drafts {
        t.execute("INSERT OR IGNORE INTO proposal_makers (landscape, draft, user, since) VALUES (?, ?, ?, ?)", params![landscape, d.id, person(t, user)?, now])?;
        settle(t, landscape, (&p.model, d), Some(user), now)?;
    }
    Ok(())
}

/// Finds out once who worked on the proposals that there were before this was kept, from the changes themselves.
pub(crate) fn begins(s: &crate::store::Store) -> Result<()> {
    const DONE: &str = "proposal-makers";
    if s.db().query_row("SELECT 1 FROM about WHERE key = ?", [DONE], |_| Ok(())).optional()?.is_some() {
        return Ok(());
    }
    let all: Vec<Id> = s.db().prepare_cached("SELECT id FROM landscapes")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    for l in all {
        let mut at = -1;
        loop {
            let rows: Vec<(i64, Option<String>, i64, String)> = {
                let db = s.db();
                let mut q = db.prepare_cached("SELECT seq, user, time, delta FROM changes WHERE landscape = ? AND seq > ? ORDER BY seq LIMIT 200")?;
                q.query_map(params![l, at], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<rusqlite::Result<_>>()?
            };
            let Some(last) = rows.last().map(|r| r.0) else { break };
            at = last;
            s.all(|t| {
                for (_, user, time, delta) in rows.iter().filter(|r| r.3.contains("\"drafts\"")) {
                    // one that can't be read any more keeps nobody from starting the server
                    let (Some(u), Ok(d)) = (user, serde_json::from_str::<Delta>(delta)) else { continue };
                    let u = person(t, u)?;
                    for n in &d.drafts {
                        let id = match n {
                            DraftNews::New(x, _) => &x.id,
                            DraftNews::Changed(x, _) => &x.id,
                            DraftNews::Gone(id) => {
                                t.execute("DELETE FROM proposal_makers WHERE landscape = ? AND draft = ?", [&l, id])?;
                                continue;
                            }
                        };
                        if let DraftNews::New(x, _) | DraftNews::Changed(x, _) = n {
                            let state = match x.status {
                                DraftStatus::InProgress => "working",
                                DraftStatus::Merged => "merged",
                                DraftStatus::Archived => "closed",
                            };
                            let q = "INSERT INTO proposals (landscape, draft, state, created) VALUES (?, ?, ?, ?) ON CONFLICT (landscape, draft) DO UPDATE SET state = excluded.state";
                            t.execute(q, params![l, id, state, time])?;
                        }
                        t.execute("INSERT OR IGNORE INTO proposal_makers (landscape, draft, user, since) SELECT ?1, ?2, id, ?4 FROM users WHERE id = ?3", params![l, id, u, time])?;
                    }
                }
                Ok(())
            })?;
        }
    }
    s.db().execute("INSERT OR IGNORE INTO about (key, value) VALUES (?, 'yes')", [DONE])?;
    Ok(())
}

impl Service {
    /// The rules of a landscape, and how it stands with each proposal that somebody sees.
    pub fn standings(&self, landscape: &str, user: &str) -> Result<(Rules, Vec<Standing>)> {
        let p = self.hub.look(landscape, |l| l.project_for(user))?;
        let db = self.store.db();
        caller(&db, landscape, user)?.check(Right::Browse)?;
        let (rules, mut k) = (rules_of(&db, landscape)?, kept(&db, landscape, None)?);
        let all = p.drafts.iter().map(|d| standing(&db, landscape, &mut k, (&p.model, d), &rules)).collect::<Result<_>>()?;
        Ok((rules, all))
    }

    /// Looks at who asks, does something to what's kept of a proposal, and tells of it. Whoever asks has to see the proposal, and to be able to change it.
    /// Nobody changes or merges it meanwhile.
    fn with_proposal(&self, landscape: &str, user: &str, draft: &str, f: impl FnOnce(&Connection, &Model, &Draft, i64) -> Result<()>) -> Result<Standing> {
        let (s, told) = self.hub.look(landscape, |l| {
            let p = l.project_for(user);
            let d = p.drafts.iter().find(|d| d.id == draft).ok_or(Error::NotFound)?;
            self.store.all(|t| self.do_with(t, landscape, user, (&p.model, d), f))
        })??;
        if !s.private {
            self.hub.tell(landscape, "proposals", json!({ "draft": draft }), None);
            told.into_iter().for_each(|u| self.hub.tell(landscape, "notice", json!({}), Some(u)));
        }
        Ok(s)
    }

    fn do_with(&self, t: &Connection, landscape: &str, user: &str, (m, d): (&Model, &Draft), f: impl FnOnce(&Connection, &Model, &Draft, i64) -> Result<()>) -> Result<(Standing, Vec<Id>)> {
        let now = self.now();
        caller(t, landscape, user)?.check(Right::Change)?;
        if d.status != DraftStatus::InProgress {
            return Err(Error::Conflict("This proposal is closed.".into()));
        }
        if private_to(d).is_none() {
            let q = "INSERT OR IGNORE INTO proposals (landscape, draft, state, created) VALUES (?, ?, 'working', ?)";
            t.execute(q, params![landscape, d.id, now])?;
        }
        f(t, m, d, now)?;
        Ok((settle(t, landscape, (m, d), Some(user), now)?, crate::following::just_told(t, landscape, now)?))
    }

    /// Says that others are to look at a proposal, or that it's being worked on again. One that nobody else saw is shown to them by that.
    pub fn set_ready(&self, landscape: &str, user: &str, draft: &str, ready: bool) -> Result<Standing> {
        if ready {
            let hidden = self.hub.look(landscape, |l| l.project_for(user).drafts.iter().any(|d| d.id == draft && private_to(d).is_some()).then_some(l.seq))?;
            if let Some(base) = hidden {
                self.hub.ask(landscape, user, &Request { id: new_id(), base, deed: Deed::ShowDraft { draft: draft.into() } })?;
            }
        }
        self.with_proposal(landscape, user, draft, |t, _, _, now| {
            let q = "UPDATE proposals SET ready = CASE WHEN ?1 = 0 THEN NULL ELSE COALESCE(ready, ?2) END WHERE landscape = ?3 AND draft = ?4";
            t.execute(q, params![ready, now, landscape, draft])?;
            Ok(())
        })
    }

    /// Asks somebody to look at a proposal, or doesn't any more.
    pub fn ask_reviewer(&self, landscape: &str, user: &str, draft: &str, whom: &str, on: bool) -> Result<Standing> {
        self.with_proposal(landscape, user, draft, |t, m, d, now| {
            if !on {
                t.execute("DELETE FROM reviewers WHERE landscape = ? AND draft = ? AND user = ?", [landscape, draft, whom])?;
                crate::following::take_back(t, whom, landscape, "review-asked", draft)?;
                return Ok(());
            }
            if private_to(d).is_some() {
                return Err(Error::Conflict("Nobody else sees this proposal. Show it first.".into()));
            }
            // who may not change anything can't approve anything either, and a program isn't asked
            let fits = hears(t, whom)?.as_deref() == Some(whom) && caller(t, landscape, whom).is_ok_and(|c| c.may(Right::Change));
            if !fits {
                return Err(Error::Bad("Only people who may change this landscape can be asked.".into()));
            }
            if one(t, landscape, m, d)?.makers.iter().any(|m| m == whom) {
                return Err(Error::Bad("They worked on it themselves.".into()));
            }
            if t.query_row("SELECT count(*) FROM reviewers WHERE landscape = ? AND draft = ?", [landscape, draft], |r| r.get::<_, i64>(0))? >= MOST_ASKED {
                return Err(Error::Conflict(format!("{MOST_ASKED} people are the most that can be asked.")));
            }
            if t.execute("INSERT OR IGNORE INTO reviewers (landscape, draft, user, by, created) VALUES (?, ?, ?, ?, ?)", params![landscape, draft, whom, user, now])? > 0 {
                tell(t, &Tidings { landscape, kind: "review-asked", what: "proposal", item: draft, name: &d.name, text: "" }, vec![whom.into()], Some(user), now)?;
            }
            Ok(())
        })
    }

    /// Says something about a proposal, and whether it can be merged as it is.
    pub fn review(&self, landscape: &str, user: &str, draft: &str, n: &NewReview) -> Result<Standing> {
        let (id, text) = (checked(&n.id)?, n.text.trim().chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect::<String>());
        if text.chars().count() > LONGEST {
            return Err(Error::Bad(format!("This is too long. {LONGEST} characters are the most.")));
        }
        if text.is_empty() && n.verdict != Verdict::Approve {
            return Err(Error::Bad("Say what it's about.".into()));
        }
        self.with_proposal(landscape, user, draft, |t, m, d, now| {
            if private_to(d).is_some() {
                return Err(Error::Conflict("Nobody else sees this proposal. Show it first.".into()));
            }
            let there: Option<(Id, Id, Id)> = t.query_row("SELECT landscape, draft, user FROM reviews WHERE id = ?", [&id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional()?;
            if let Some(x) = there {
                // only the answer got lost
                return if x == (landscape.into(), draft.into(), user.into()) { Ok(()) } else { Err(Error::Conflict("There's something with this id already.".into())) };
            }
            if n.revision != d.revision {
                return Err(Error::Conflict("The proposal was changed since you looked. Look at it again.".into()));
            }
            let s = one(t, landscape, m, d)?;
            let own = s.makers.contains(&person(t, user)?);
            if n.verdict == Verdict::Approve && own {
                return Err(Error::NotAllowed("Nobody approves what they worked on themselves.".into()));
            }
            if n.verdict == Verdict::Approve && s.ready.is_none() {
                return Err(Error::Conflict("It isn't ready for review yet.".into()));
            }
            if s.reviews.len() as i64 >= MOST_REVIEWS {
                return Err(Error::Conflict("Too much was said about this proposal already.".into()));
            }
            let q = "INSERT INTO reviews (id, landscape, draft, user, verdict, text, time, revision) VALUES (?, ?, ?, ?, ?, ?, ?, ?)";
            t.execute(q, params![id, landscape, draft, user, word(n.verdict), text, now, d.revision as i64])?;
            crate::following::take_back(t, user, landscape, "review-asked", draft)?;
            let name: String = t.query_row("SELECT name FROM names WHERE id = ?", [user], |r| r.get(0))?;
            let said = json!({ "id": id, "proposal": draft, "name": d.name, "user": user, "by": name, "verdict": n.verdict, "text": text, "revision": d.revision });
            crate::hooks::tell(t, landscape, Some(user), ("review", "created"), &id, &d.name, said.as_object().cloned().unwrap_or_default(), None, now)?;
            let kind = match n.verdict {
                Verdict::Approve => "review-approved",
                Verdict::AskForChanges => "review-changes",
                Verdict::Comment => "review-comment",
            };
            let to = s.makers.iter().cloned().chain(crate::following::followers(t, landscape, "proposal", draft)?).collect();
            tell(t, &Tidings { landscape, kind, what: "proposal", item: draft, name: &d.name, text: &text }, to, Some(user), now)
        })
    }

    /// Decides what a landscape asks for before it's changed. Only an admin does, and no program: it could open the way for itself.
    pub fn set_rules_of(&self, landscape: &str, user: &str, r: Rules) -> Result<Rules> {
        if r.approvals > MOST_APPROVALS {
            return Err(Error::Bad(format!("There can be {MOST_APPROVALS} approvals at most.")));
        }
        let (r, now) = (r.tidy(), self.now());
        // nothing is changed by the old ones while the new ones are kept
        self.hub.look(landscape, |l| self.store.all(|t| {
            let p = l.project();
            caller(t, landscape, user)?.check(Right::Manage)?;
            people_only(t, user, "Only a person decides how this landscape is changed.")?;
            t.execute("DELETE FROM landscape_rules WHERE landscape = ?", [landscape])?;
            if r.only_proposals {
                t.execute("INSERT INTO landscape_rules (landscape, approvals, owners, by, changed) VALUES (?, ?, ?, ?, ?)", params![landscape, r.approvals, r.owners, user, now])?;
            }
            request::detail("rules", json!(r));
            for d in p.drafts.iter().filter(|d| d.status == DraftStatus::InProgress) {
                settle(t, landscape, (&p.model, d), Some(user), now)?;
            }
            Ok(())
        }))??;
        self.hub.tell(landscape, "proposals", json!({}), None);
        Ok(r)
    }
}

// ------------------------------------------------------------------------- over HTTP

pub fn routes() -> Router<App> {
    Router::new()
        .route("/landscapes/{l}/proposals", get(all))
        .route("/landscapes/{l}/proposals/{d}", patch(change))
        .route("/landscapes/{l}/proposals/{d}/reviews", post(add))
        .route("/landscapes/{l}/proposals/{d}/reviewers/{u}", put(ask).delete(dont_ask))
        .route("/landscapes/{l}/rules", put(rules))
}

async fn all(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        caller(&s.store.db(), &l, &me.user)?;
        let (rules, proposals) = s.standings(&l, &me.user)?;
        Ok(Json(json!({ "rules": rules, "proposals": proposals })))
    }).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ready {
    ready: bool,
}

/// Whether somebody may look at it at all, before anything is looked up in it.
fn may_look(s: &Service, l: &str, user: &str) -> Result<()> {
    caller(&s.store.db(), l, user)?.check(Right::Change)
}

async fn change(State(s): State<App>, Who(me): Who, Path((l, d)): Path<(String, String)>, Json(n): Json<Ready>) -> Result<Json<Value>> {
    let (l, d) = (checked(&l)?, checked(&d)?);
    apart(move || {
        may_look(&s, &l, &me.user)?;
        Ok(Json(json!(s.set_ready(&l, &me.user, &d, n.ready)?)))
    }).await
}

async fn add(State(s): State<App>, Who(me): Who, Path((l, d)): Path<(String, String)>, Json(n): Json<NewReview>) -> Result<Json<Value>> {
    let (l, d) = (checked(&l)?, checked(&d)?);
    apart(move || {
        may_look(&s, &l, &me.user)?;
        Ok(Json(json!(s.review(&l, &me.user, &d, &n)?)))
    }).await
}

async fn ask(State(s): State<App>, Who(me): Who, Path((l, d, u)): Path<(String, String, String)>) -> Result<Json<Value>> {
    let (l, d, u) = (checked(&l)?, checked(&d)?, checked(&u)?);
    apart(move || {
        may_look(&s, &l, &me.user)?;
        Ok(Json(json!(s.ask_reviewer(&l, &me.user, &d, &u, true)?)))
    }).await
}

async fn dont_ask(State(s): State<App>, Who(me): Who, Path((l, d, u)): Path<(String, String, String)>) -> Result<Json<Value>> {
    let (l, d, u) = (checked(&l)?, checked(&d)?, checked(&u)?);
    apart(move || {
        may_look(&s, &l, &me.user)?;
        Ok(Json(json!(s.ask_reviewer(&l, &me.user, &d, &u, false)?)))
    }).await
}

async fn rules(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(r): Json<Rules>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        caller(&s.store.db(), &l, &me.user)?.check(Right::Manage)?;
        Ok(Json(json!(s.set_rules_of(&l, &me.user, r)?)))
    }).await
}
