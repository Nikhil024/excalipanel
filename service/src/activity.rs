//! What's looked at and changed (C17). Changes are counted from what the server keeps of them anyway, and views as the app tells of
//! them. Both are counted for each day, and by who, for 90 days. After that only how many there were is kept.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::orgs::{LandscapeInfo, caller, role};
use crate::policy::{Right, Role};
use crate::Service;
use crate::sql::{OptionalExtension, params};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::search::Hit;
use excalidraw_rs::architecture::shared::Delta;
use excalidraw_rs::architecture::{Id, Kind, Model};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

/// How many days are kept one by one, with who it was.
pub const DAYS: i64 = 90;
/// Whoever opens the same again within this has had it open all along, say in another tab or after a break of the connection.
const SAME_VISIT: i64 = 30 * 60 * 1000;
/// The day that everything older is under.
const BEFORE: i64 = 0;

/// The same as in the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Range {
    Today,
    Yesterday,
    Week,
    Month,
    #[default]
    All,
}

impl Range {
    /// The first and the last day of it.
    fn days(self, today: i64) -> (i64, i64) {
        match self {
            Range::Today => (today, today),
            Range::Yesterday => (today - 1, today - 1),
            Range::Week => (today - 6, today),
            Range::Month => (today - 29, today),
            Range::All => (BEFORE, today),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Used {
    pub landscape: Id,
    /// What the landscape is called.
    pub within: String,
    pub id: Id,
    /// `diagram` or `flow`.
    pub kind: &'static str,
    pub name: String,
    /// Where it is, as far as it's told in lists.
    pub place: String,
    pub views: i64,
    /// How many people that was, as far as it's still known.
    pub viewers: usize,
    pub changes: i64,
    /// Who changed it, the most first.
    pub changed_by: Vec<By>,
    /// Who looked at it. Only for admins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewed_by: Option<Vec<By>>,
    /// The last time within the days that were asked for. 0 if it never was.
    pub last_viewed: i64,
    pub last_changed: i64,
}

/// Something that was looked for, and what the landscape is called that it's in.
#[derive(Clone, Debug)]
pub struct Found {
    pub landscape: Id,
    pub within: String,
    pub hit: Hit,
}

#[derive(Clone, Debug, Serialize)]
pub struct By {
    pub user: Id,
    pub name: String,
    pub count: i64,
    pub last: i64,
}

/// A day where the server is, counted as in the app.
pub fn day_of(time: i64) -> i64 {
    use chrono::Datelike;
    let t = chrono::DateTime::from_timestamp_millis(time).unwrap_or_default().with_timezone(&chrono::Local);
    (t.date_naive().num_days_from_ce() - 719_163) as i64
}

/// A diagram or a flow: which of the two, its name, where it is, and its domain.
fn item(m: &Model, id: &str) -> Option<(&'static str, String, String, Id)> {
    let f = m.flows.get(id);
    let d = m.diagrams.get(f.map_or(id, |f| &f.diagram))?;
    let o = m.objects.get(&d.scope)?;
    let domain = m.domains.get(&o.domain).map(|x| x.name.clone()).unwrap_or_default();
    let place = if o.parent.is_none() { domain } else { format!("{domain} / {}", o.name) };
    Some(match f {
        Some(f) => ("flow", f.name.clone(), format!("{place} / {}", d.name), o.domain.clone()),
        None => ("diagram", d.name.clone(), place, o.domain.clone()),
    })
}

impl Service {
    /// Somebody opened a diagram or a flow. Having it open for long is no more than that, and neither is opening it twice.
    pub fn opened(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        let there = self.hub.look(landscape, |x| item(&x.project().model, id).is_some())?;
        let now = self.now();
        self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Browse)?;
            if !there {
                return Err(Error::NotFound);
            }
            let q = "SELECT max(last) FROM activity WHERE landscape = ? AND item = ? AND what = 'view' AND user = ?";
            let last: Option<i64> = t.query_row(q, params![landscape, id, user], |r| r.get(0)).optional()?.flatten();
            if let Some(l) = last.filter(|l| now - l < SAME_VISIT) {
                let q = "UPDATE activity SET last = ? WHERE landscape = ? AND item = ? AND what = 'view' AND user = ? AND last = ?";
                t.execute(q, params![now, landscape, id, user, l])?;
                return Ok(());
            }
            t.execute(
                "INSERT INTO activity (landscape, item, what, day, user, count, last) VALUES (?, ?, 'view', ?, ?, 1, ?)
                    ON CONFLICT (landscape, item, what, day, user) DO UPDATE SET count = activity.count + 1, last = excluded.last",
                params![landscape, id, day_of(now), user, now],
            )?;
            Ok(())
        })
    }

    /// Counts the changes that weren't counted yet. Each is counted once, however many do this and whatever is cut off.
    pub fn count_changes(&self, landscape: &str) -> Result<()> {
        loop {
            let done = self.store.all(|t| {
                let at: i64 = t.query_row("SELECT seq FROM counted WHERE landscape = ?", [landscape], |r| r.get(0)).optional()?.unwrap_or(0);
                let mut q = t.prepare_cached("SELECT seq, user, time, delta FROM changes WHERE landscape = ? AND seq > ? ORDER BY seq LIMIT 200")?;
                let rows = q.query_map(params![landscape, at], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, i64>(2)?, r.get::<_, String>(3)?)))?;
                let (mut last, mut n) = (at, 0);
                for r in rows {
                    let (seq, user, time, delta) = r?;
                    (last, n) = (seq, n + 1);
                    // what the server does by itself is nobody's work
                    let Some(user) = user else { continue };
                    let d: Delta = serde_json::from_str(&delta)?;
                    for c in d.changes.iter().filter(|c| matches!(c.kind, Kind::Diagram | Kind::Flow) && c.after.is_some()) {
                        t.execute(
                            "INSERT INTO activity (landscape, item, what, day, user, count, last) VALUES (?, ?, 'change', ?, ?, 1, ?)
                                ON CONFLICT (landscape, item, what, day, user) DO UPDATE SET count = activity.count + 1, last = max(activity.last, excluded.last)",
                            params![landscape, c.id, day_of(time), user, time],
                        )?;
                    }
                }
                if n > 0 {
                    t.execute("INSERT INTO counted (landscape, seq) VALUES (?, ?) ON CONFLICT (landscape) DO UPDATE SET seq = excluded.seq", params![landscape, last])?;
                }
                Ok(n < 200)
            })?;
            if done {
                return Ok(());
            }
        }
    }

    /// Puts what's older than `DAYS` together, without who it was. Gives how many rows that took.
    pub fn fold_activity(&self) -> Result<usize> {
        let before = day_of(self.now()) - DAYS + 1;
        self.store.all(|t| {
            crate::recap::keep_years(t, before)?;
            t.execute(
                "INSERT INTO activity (landscape, item, what, day, user, count, last)
                    SELECT landscape, item, what, ?1, '', sum(count), max(last) FROM activity WHERE day < ?2 AND day <> ?1 GROUP BY landscape, item, what
                    ON CONFLICT (landscape, item, what, day, user) DO UPDATE SET count = activity.count + excluded.count, last = max(activity.last, excluded.last)",
                params![BEFORE, before],
            )?;
            Ok(t.execute("DELETE FROM activity WHERE day < ? AND day <> ?", params![before, BEFORE])?)
        })
    }

    /// The landscapes that somebody may look at, or one of them.
    pub(crate) fn seen_landscapes(&self, organization: &str, user: &str, one: Option<&str>) -> Result<Vec<LandscapeInfo>> {
        let mut all = self.landscapes(organization, user)?;
        all.retain(|l| one.is_none_or(|o| l.id == o));
        if one.is_some() && all.is_empty() { Err(Error::NotFound) } else { Ok(all) }
    }

    /// What fits some words in the landscapes that somebody may look at, or in one of them. The best of each come first, `most` at most.
    pub fn search(&self, organization: &str, user: &str, text: &str, one: Option<&str>, most: usize) -> Result<Vec<Found>> {
        let text: String = text.trim().chars().take(200).collect();
        let mut out = vec![];
        for l in self.seen_landscapes(organization, user, one)?.into_iter().filter(|_| !text.is_empty()) {
            let hits = self.hub.look(&l.id, |x| {
                let (p, m) = (x.project(), &x.project().model);
                excalidraw_rs::architecture::search::search(p, m, &excalidraw_rs::architecture::Graph::new(m), &text, None)
            });
            let hits = match hits {
                Ok(h) => h,
                // it was deleted just now
                Err(Error::NotFound) => continue,
                Err(e) => return Err(e),
            };
            out.extend(hits.into_iter().take(most).map(|hit| Found { landscape: l.id.clone(), within: l.name.clone(), hit }));
        }
        Ok(out)
    }

    /// How much each diagram and flow was used in some days. Only what's still there, and only of landscapes that whoever asks may
    /// look at, so what they may not see doesn't even take a place in a ranking.
    pub fn activity(&self, organization: &str, user: &str, range: Range, landscape: Option<&str>, domain: Option<&str>) -> Result<Vec<Used>> {
        let landscapes = self.seen_landscapes(organization, user, landscape)?;
        for l in &landscapes {
            self.count_changes(&l.id)?;
        }
        let (from, to) = range.days(day_of(self.now()));
        let mut out = vec![];
        for l in landscapes {
            let rows: Vec<(Id, bool, Id, Option<String>, i64, i64)> = {
                let db = self.store.db();
                // looked at again along with the counts
                let c = match caller(&db, &l.id, user) {
                    Ok(c) => c,
                    Err(Error::NotFound) => continue,
                    Err(e) => return Err(e),
                };
                debug_assert_eq!(c.organization, organization);
                let q = "SELECT a.item, a.what = 'view', a.user, u.name, sum(a.count), max(a.last) FROM activity a LEFT JOIN users u ON u.id = a.user
                    WHERE a.landscape = ? AND a.day BETWEEN ? AND ? GROUP BY a.item, a.what, a.user, u.name ORDER BY sum(a.count) DESC, u.name NULLS FIRST, a.item, a.what, a.user";
                let mut q = db.prepare_cached(q)?;
                q.query_map(params![l.id, from, to], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?.collect::<rusqlite::Result<_>>()?
            };
            let mut all: BTreeMap<Id, Used> = BTreeMap::new();
            for (id, is_view, by, name, count, last) in rows {
                let u = all.entry(id).or_insert_with(|| Used { viewed_by: (l.role == Role::Admin).then(Vec::new), ..Default::default() });
                let who = name.map(|name| By { user: by, name, count, last });
                if is_view {
                    u.views += count;
                    u.last_viewed = u.last_viewed.max(last);
                    u.viewers += usize::from(who.is_some());
                    if let Some(l) = &mut u.viewed_by {
                        l.extend(who);
                    }
                } else {
                    u.changes += count;
                    u.last_changed = u.last_changed.max(last);
                    u.changed_by.extend(who);
                }
            }
            self.hub.look(&l.id, |x| {
                for (id, u) in all {
                    let Some((kind, name, place, of)) = item(&x.project().model, &id) else { continue };
                    if domain.is_none_or(|d| d == of) {
                        out.push(Used { landscape: l.id.clone(), within: l.name.clone(), id, kind, name, place, ..u });
                    }
                }
            })?;
        }
        Ok(out)
    }

    /// What somebody opened last, latest first. Only theirs, and only what they may still see.
    pub fn recents(&self, user: &str, organization: Option<&str>) -> Result<Vec<Value>> {
        let rows: Vec<(Id, Id, i64)> = {
            let db = self.store.db();
            let q = "SELECT a.landscape, a.item, max(a.last) FROM activity a JOIN landscapes l ON l.id = a.landscape
                WHERE a.user = ?1 AND a.what = 'view' AND l.deleted IS NULL AND (?2 IS NULL OR l.organization = ?2) GROUP BY a.landscape, a.item ORDER BY max(a.last) DESC, a.landscape, a.item LIMIT 100";
            let mut q = db.prepare_cached(q)?;
            q.query_map(params![user, organization], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?
        };
        let mut may: HashMap<Id, bool> = HashMap::new();
        let mut out = vec![];
        for (l, id, time) in rows {
            let fine = match may.get(&l) {
                Some(f) => *f,
                None => {
                    let f = caller(&self.store.db(), &l, user).is_ok();
                    may.insert(l.clone(), f);
                    f
                }
            };
            if !fine {
                continue;
            }
            let found = self.hub.look(&l, |x| item(&x.project().model, &id).map(|i| (i, x.project().model.landscape.name.clone())))?;
            if let Some(((kind, name, place, _), within)) = found {
                out.push(json!({ "landscape": l, "within": within, "id": id, "kind": kind, "name": name, "place": place, "time": time }));
            }
        }
        out.truncate(20);
        Ok(out)
    }

    /// The last things that were done to the landscapes that somebody may look at.
    pub fn news(&self, organization: &str, user: &str) -> Result<Vec<Value>> {
        let mut out = vec![];
        for l in self.seen_landscapes(organization, user, None)? {
            self.hub.look(&l.id, |x| {
                for e in x.project().journal.iter().rev().take(20) {
                    out.push(json!({
                        "landscape": l.id, "within": l.name, "time": e.time, "author": e.author, "op": e.op, "label": e.detail,
                        "subject": e.subject.as_ref().map(|s| s.name.clone()).unwrap_or_default(),
                    }));
                }
            })?;
        }
        out.sort_by_key(|e| std::cmp::Reverse(e["time"].as_i64()));
        out.truncate(20);
        Ok(out)
    }
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/landscapes/{l}/views", post(view))
        .route("/organizations/{o}/activity", get(activity))
        .route("/organizations/{o}/news", get(news))
        .route("/recents", get(recents))
}

#[derive(Deserialize)]
struct View {
    /// A diagram or a flow.
    item: Id,
}

async fn view(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(v): Json<View>) -> Result<StatusCode> {
    let (l, i) = (checked(&l)?, checked(&v.item)?);
    apart(move || {
        // nothing is even opened for somebody who may not
        caller(&s.store.db(), &l, &me.user)?;
        s.opened(&l, &me.user, &i)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Which {
    #[serde(default)]
    range: Range,
    landscape: Option<Id>,
    domain: Option<Id>,
    /// How many of each list. 20 if nothing is said.
    most: Option<usize>,
}

async fn activity(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Query(w): Query<Which>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    let (l, d) = (w.landscape.as_deref().map(checked).transpose()?, w.domain.as_deref().map(checked).transpose()?);
    apart(move || {
        role(&s.store.db(), &o, &me.user)?;
        let all = s.activity(&o, &me.user, w.range, l.as_deref(), d.as_deref())?;
        let top = |of: fn(&Used) -> (i64, i64)| {
            let mut v: Vec<&Used> = all.iter().filter(|u| of(u).0 > 0).collect();
            v.sort_by(|a, b| of(b).cmp(&of(a)).then_with(|| a.id.cmp(&b.id)));
            v.truncate(w.most.unwrap_or(20).min(1000));
            json!(v)
        };
        Ok(Json(json!({ "range": w.range, "days": DAYS, "viewed": top(|u| (u.views, u.last_viewed)), "changed": top(|u| (u.changes, u.last_changed)) })))
    }).await
}

async fn news(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!(s.news(&o, &me.user)?)))).await
}

async fn recents(State(s): State<App>, Who(me): Who, Query(q): Query<HashMap<String, String>>) -> Result<Json<Value>> {
    let o = q.get("organization").map(|o| checked(o)).transpose()?;
    apart(move || Ok(Json(json!(s.recents(&me.user, o.as_deref())?)))).await
}
