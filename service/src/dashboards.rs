//! Dashboards of a shared landscape: the pages themselves, what other programs answered for their tiles, and how numbers were from day to day. They're beside
//! the landscape, as releases are. What a landscape's own numbers are is worked out by `architecture::dashboards`, the same as in the app.
//!
//! Only an admin has the server ask somewhere, as it could reach what others can't. `docs/architecture/dashboards.md` has the rest.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::keys::people_only;
use crate::orgs::{Caller, caller};
use crate::outside::Refused;
use crate::policy::Right;
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, print_of};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use excalidraw_rs::architecture::dashboards::{self, AnySource, Dashboard, Facts, Got, MOST_ANSWER, MOST_BOARDS, MOST_POINTS, Measure, Said, Show, Source, Tile, answer, day_ms, own, question, tidied, to_keep};
use excalidraw_rs::architecture::{Graph, Id, Model, Project};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

/// `seen` is when somebody looked last, as nobody is asked every few minutes for a page that's open nowhere. `noted` is the last day that numbers were kept.
pub const TABLES: &str = "
CREATE TABLE dashboards (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, id TEXT NOT NULL, body TEXT NOT NULL, made_by TEXT NOT NULL, created INTEGER NOT NULL, updated INTEGER NOT NULL,
  PRIMARY KEY (landscape, id)
) STRICT;
CREATE TABLE dashboards_of (landscape TEXT PRIMARY KEY REFERENCES landscapes ON DELETE CASCADE, seen INTEGER NOT NULL, noted TEXT) STRICT;
CREATE TABLE tile_secrets (
  landscape TEXT NOT NULL, dashboard TEXT NOT NULL, tile TEXT NOT NULL, origin TEXT NOT NULL, sealed TEXT NOT NULL, made_by TEXT NOT NULL, PRIMARY KEY (landscape, dashboard, tile),
  FOREIGN KEY (landscape, dashboard) REFERENCES dashboards ON DELETE CASCADE
) STRICT;
CREATE TABLE tile_answers (
  landscape TEXT NOT NULL, dashboard TEXT NOT NULL, tile TEXT NOT NULL, asks TEXT NOT NULL, body TEXT, due INTEGER NOT NULL, taken INTEGER, PRIMARY KEY (landscape, dashboard, tile),
  FOREIGN KEY (landscape, dashboard) REFERENCES dashboards ON DELETE CASCADE
) STRICT;
CREATE INDEX tile_answers_due ON tile_answers (due);
CREATE TABLE numbers_kept (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, what TEXT NOT NULL, day TEXT NOT NULL, value REAL NOT NULL, PRIMARY KEY (landscape, what, day)
) STRICT;
";

const MINUTE: i64 = 60 * 1000;
const DAY: i64 = 24 * 60 * MINUTE;
/// How often other programs are asked while somebody looks, and if nobody does.
const OFTEN: i64 = 5 * MINUTE;
const SELDOM: i64 = 12 * 60 * MINUTE;
/// Somebody looked within this long.
const LOOKED: i64 = DAY;
const ASKING: i64 = MINUTE;
/// How many tiles of a landscape ask other programs, and how many are asked at once: for everybody, for an organization, and for one landscape.
const MOST_OUTSIDE: usize = 50;
const AT_ONCE: (usize, usize, usize) = (16, 8, 4);

/// A dashboard as it's to be, and as of when it was seen before. Nothing for a new one.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Put {
    pub dashboard: Dashboard,
    #[serde(default)]
    pub seen: Option<i64>,
}

/// All of them with what's known besides.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Kept {
    pub dashboards: Vec<Dashboard>,
    /// What other programs answered last, by the dashboard and the tile.
    pub answers: BTreeMap<String, Got>,
    /// The numbers of each day by what they're kept as.
    pub numbers: BTreeMap<String, Vec<(i64, f64)>>,
    /// The tiles that have a secret, in the same way as the answers.
    pub secrets: Vec<String>,
}

fn name_of(dashboard: &str, tile: &str) -> String {
    format!("{dashboard}/{tile}")
}

fn origin(t: &Tile) -> Option<String> {
    crate::outside::origin(t.outside_address()?)
}

/// What's asked for a tile, so that another question isn't taken for the same.
fn asks(t: &Tile) -> String {
    print_of(&format!("{}{:?}", serde_json::to_string(&t.source).unwrap_or_default(), t.show))[..32].into()
}

fn all(db: &Connection, landscape: &str) -> Result<Vec<Dashboard>> {
    let mut q = db.prepare_cached("SELECT body FROM dashboards WHERE landscape = ? ORDER BY created, id")?;
    let l: Vec<String> = q.query_map([landscape], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let mut l: Vec<Dashboard> = l.iter().filter_map(|b| serde_json::from_str(b).ok()).collect();
    l.sort_by(|a, b| a.order.total_cmp(&b.order).then(a.created.cmp(&b.created)).then_with(|| a.id.cmp(&b.id)));
    Ok(l)
}

fn write(t: &Connection, landscape: &str, d: &Dashboard, by: &str, now: i64) -> Result<()> {
    let q = "INSERT INTO dashboards (landscape, id, body, made_by, created, updated) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT (landscape, id) DO UPDATE SET body = excluded.body, updated = excluded.updated";
    t.prepare_cached(q)?.execute(params![landscape, d.id, serde_json::to_string(d)?, by, d.created, d.updated])?;
    let outside: Vec<&Tile> = d.tiles.iter().filter(|t| t.is_outside()).collect();
    for (tile, was) in t.prepare_cached("SELECT tile, asks FROM tile_answers WHERE landscape = ? AND dashboard = ?")?.query_map([landscape, &d.id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()? {
        if !outside.iter().any(|x| x.id == tile && asks(x) == was) {
            t.execute("DELETE FROM tile_answers WHERE landscape = ? AND dashboard = ? AND tile = ?", [landscape, &d.id, &tile])?;
        }
    }
    for (tile, was) in t.prepare_cached("SELECT tile, origin FROM tile_secrets WHERE landscape = ? AND dashboard = ?")?.query_map([landscape, &d.id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()? {
        // a secret is for one server, and goes once the tile asks another one
        if !outside.iter().any(|x| x.id == tile && origin(x).as_deref() == Some(&was)) {
            t.execute("DELETE FROM tile_secrets WHERE landscape = ? AND dashboard = ? AND tile = ?", [landscape, &d.id, &tile])?;
        }
    }
    for x in outside {
        t.prepare_cached("INSERT OR IGNORE INTO tile_answers (landscape, dashboard, tile, asks, due) VALUES (?, ?, ?, ?, ?)")?.execute(params![landscape, d.id, x.id, asks(x), now])?;
    }
    forget_gone(t, landscape)?;
    // what's new in it is noted today
    t.execute("INSERT INTO dashboards_of (landscape, seen) VALUES (?1, ?2) ON CONFLICT (landscape) DO UPDATE SET noted = NULL, seen = excluded.seen", params![landscape, now])?;
    Ok(())
}

/// Forgets the numbers that were noted of other programs for tiles that are gone. Those of the landscape itself are the same for any tile.
fn forget_gone(t: &Connection, landscape: &str) -> Result<()> {
    let there: BTreeSet<String> = all(t, landscape)?.into_iter().flat_map(|d| d.tiles).map(|x| x.id).collect();
    let kept: Vec<String> = t.prepare_cached("SELECT DISTINCT what FROM numbers_kept WHERE landscape = ? AND substr(what, 1, 5) = 'tile/'")?.query_map([landscape], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    for w in kept.iter().filter(|w| !w["tile/".len()..].rsplit_once('/').is_some_and(|(id, _)| there.contains(id))) {
        t.execute("DELETE FROM numbers_kept WHERE landscape = ? AND what = ?", [landscape, w])?;
    }
    Ok(())
}

/// One tile that's asked for.
struct Ask {
    landscape: Id,
    dashboard: Id,
    tile: Tile,
    asks: String,
    sealed: Option<String>,
}

impl Service {
    /// All of them, for whoever may look at the landscape.
    pub fn dashboards(&self, landscape: &str) -> Result<Kept> {
        let now = self.now();
        let db = self.store.db();
        let dashboards = all(&db, landscape)?;
        if dashboards.is_empty() {
            return Ok(Kept::default());
        }
        db.execute("UPDATE dashboards_of SET seen = ?1 WHERE landscape = ?2 AND seen < ?3", params![now, landscape, now - MINUTE])?;
        // whoever comes after a while gets what's new soon, and not only the next time
        db.execute("UPDATE tile_answers SET due = ?1 WHERE landscape = ?2 AND due > ?3", params![now, landscape, now + OFTEN])?;
        let q = "SELECT dashboard, tile, body FROM tile_answers WHERE landscape = ? AND body IS NOT NULL";
        let answers: Vec<(String, String, String)> = db.prepare_cached(q)?.query_map([landscape], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        let secrets: Vec<(String, String)> = db.prepare_cached("SELECT dashboard, tile FROM tile_secrets WHERE landscape = ?")?.query_map([landscape], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        // only what some tile shows as a line, or has as its number from outside
        let wanted: BTreeSet<String> = dashboards.iter().flat_map(|d| &d.tiles).filter(|t| t.show == Show::Line).filter_map(Tile::kept_as).collect();
        let mut numbers = BTreeMap::new();
        for w in wanted {
            numbers.insert(w.clone(), kept(&db, landscape, &w)?);
        }
        Ok(Kept {
            answers: answers.into_iter().filter_map(|(d, t, b)| Some((name_of(&d, &t), serde_json::from_str(&b).ok()?))).collect(),
            secrets: secrets.into_iter().map(|(d, t)| name_of(&d, &t)).collect(),
            dashboards, numbers,
        })
    }

    /// Adds one or changes it. Whoever changes what somebody else changed meanwhile is told so.
    pub fn put_dashboard(&self, landscape: &str, user: &str, id: &str, n: &Put) -> Result<Dashboard> {
        let now = self.now();
        let d = tidied(Dashboard { id: checked(id)?, extra: Map::new(), ..n.dashboard.clone() }).map_err(Error::Bad)?;
        let d = self.store.all(|t| {
            let c = caller(t, landscape, user)?;
            c.check(Right::Change)?;
            let there = all(t, landscape)?;
            let was = there.iter().find(|x| x.id == d.id);
            match (was, n.seen) {
                (Some(w), s) if s != Some(w.updated) => return Err(Error::Conflict("Somebody changed this dashboard meanwhile. Look at it again first.".into())),
                (None, Some(_)) => return Err(Error::Conflict("This dashboard isn't there any more.".into())),
                (None, None) if there.len() >= MOST_BOARDS => return Err(Error::Conflict(format!("There can be {MOST_BOARDS} dashboards at most."))),
                _ => {}
            }
            let old = |x: &Tile| was.is_some_and(|w| w.tiles.iter().any(|o| o.id == x.id && o.source == x.source));
            if d.tiles.iter().any(|x| x.is_outside() && !old(x)) {
                may_ask(t, &c, user)?;
            }
            let others = there.iter().filter(|x| x.id != d.id).flat_map(|x| &x.tiles);
            if others.chain(&d.tiles).filter(|x| x.is_outside()).count() > MOST_OUTSIDE {
                return Err(Error::Conflict(format!("{MOST_OUTSIDE} tiles of a landscape can ask other programs at most.")));
            }
            // never earlier than what's there, as it's told apart by this
            let updated = was.map_or(now, |w| now.max(w.updated + 1));
            let d = Dashboard { created: was.map_or(now, |w| w.created), updated, ..d.clone() };
            write(t, landscape, &d, user, now)?;
            Ok(d)
        })?;
        self.hub.tell(landscape, "dashboards", json!({ "id": d.id }), None);
        Ok(d)
    }

    pub fn delete_dashboard(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Change)?;
            match t.execute("DELETE FROM dashboards WHERE landscape = ? AND id = ?", [landscape, id])? {
                0 => Err(Error::NotFound),
                _ => forget_gone(t, landscape),
            }
        })?;
        self.hub.tell(landscape, "dashboards", json!({ "id": id, "gone": true }), None);
        Ok(())
    }

    /// Gives a tile a secret for the server that it asks, or takes it away. It's shown to that one as a bearer token, and never told again.
    pub fn set_tile_secret(&self, landscape: &str, user: &str, (dashboard, tile): (&str, &str), secret: Option<&str>) -> Result<()> {
        let find = |t: &Connection| -> Result<String> {
            let d = all(t, landscape)?.into_iter().find(|d| d.id == dashboard).ok_or(Error::NotFound)?;
            d.tiles.iter().find(|x| x.id == tile).and_then(origin).ok_or(Error::NotFound)
        };
        let at = {
            let db = self.store.db();
            let c = caller(&db, landscape, user)?;
            may_ask(&db, &c, user)?;
            find(&db)?
        };
        let sealed = secret.map(|s| {
            let s = s.trim();
            if s.is_empty() || s.len() > 8000 || !s.bytes().all(|b| b.is_ascii_graphic()) {
                return Err(Error::Bad("The secret is one line without spaces.".into()));
            }
            self.sealed(&format!("tile {landscape} {dashboard} {tile} {at}"), s)
        }).transpose()?;
        self.store.all(|t| {
            may_ask(t, &caller(t, landscape, user)?, user)?;
            if find(t)? != at {
                return Err(Error::Conflict("Somebody changed this dashboard meanwhile. Look at it again first.".into()));
            }
            match &sealed {
                Some(x) => {
                    let q = "INSERT INTO tile_secrets (landscape, dashboard, tile, origin, sealed, made_by) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT (landscape, dashboard, tile)
                        DO UPDATE SET origin = excluded.origin, sealed = excluded.sealed, made_by = excluded.made_by";
                    t.execute(q, params![landscape, dashboard, tile, at, x, user])?;
                }
                None => drop(t.execute("DELETE FROM tile_secrets WHERE landscape = ? AND dashboard = ? AND tile = ?", [landscape, dashboard, tile])?),
            }
            t.execute("UPDATE tile_answers SET due = ? WHERE landscape = ? AND dashboard = ? AND tile = ?", params![self.now(), landscape, dashboard, tile])?;
            Ok(())
        })?;
        self.hub.tell(landscape, "dashboards", json!({ "id": dashboard }), None);
        Ok(())
    }

    /// Has all tiles of one be asked at once, twice a minute at most.
    pub fn ask_dashboard(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        let now = self.now();
        self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Change)?;
            t.execute("UPDATE tile_answers SET due = ?1 WHERE landscape = ?2 AND dashboard = ?3 AND due > ?1 AND due <= ?4", params![now, landscape, id, now + OFTEN - MINUTE / 2])?;
            Ok(())
        })
    }

    fn take_tiles(&self) -> Result<Vec<Ask>> {
        let now = self.now();
        self.store.all(|t| {
            // by the id of each, as none of a landscape is that of an organization
            let mut going: BTreeMap<Id, usize> = BTreeMap::new();
            let mut all = 0;
            let q = "SELECT a.landscape, l.organization FROM tile_answers a JOIN landscapes l ON l.id = a.landscape WHERE a.taken > ?";
            for r in t.prepare_cached(q)?.query_map([now - ASKING], |r| Ok([r.get::<_, Id>(0)?, r.get(1)?]))? {
                r?.into_iter().for_each(|i| *going.entry(i).or_default() += 1);
                all += 1;
            }
            let q = "SELECT a.landscape, a.dashboard, a.tile, a.asks, l.organization FROM tile_answers a JOIN landscapes l ON l.id = a.landscape JOIN organizations o ON o.id = l.organization
                WHERE a.due <= ?1 AND (a.taken IS NULL OR a.taken <= ?2) AND l.deleted IS NULL AND COALESCE(o.settings -> 'integrations', 'false') <> 'false' ORDER BY a.due, a.landscape, a.tile";
            let rows: Vec<[String; 5]> = t.prepare_cached(q)?.query_map(params![now, now - ASKING], |r| Ok([r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?]))?.collect::<rusqlite::Result<_>>()?;
            let mut out = vec![];
            for [landscape, dashboard, tile, asks, organization] in rows {
                if all >= AT_ONCE.0 {
                    break;
                }
                let n = |i: &Id| going.get(i).copied().unwrap_or_default();
                if n(&organization) >= AT_ONCE.1 || n(&landscape) >= AT_ONCE.2 {
                    continue;
                }
                let q = "SELECT d.body, s.sealed FROM dashboards d LEFT JOIN tile_secrets s ON s.landscape = d.landscape AND s.dashboard = d.id AND s.tile = ?3 WHERE d.landscape = ?1 AND d.id = ?2";
                let (body, sealed): (String, Option<String>) = t.prepare_cached(q)?.query_row([&landscape, &dashboard, &tile], |r| Ok((r.get(0)?, r.get(1)?)))?;
                let Some(x) = serde_json::from_str::<Dashboard>(&body).ok().and_then(|d| d.tiles.into_iter().find(|x| x.id == tile)) else { continue };
                [&landscape, &organization].into_iter().for_each(|i| *going.entry(i.clone()).or_default() += 1);
                all += 1;
                t.execute("UPDATE tile_answers SET taken = ? WHERE landscape = ? AND dashboard = ? AND tile = ?", params![now, landscape, dashboard, tile])?;
                out.push(Ask { landscape, dashboard, tile: x, asks, sealed });
            }
            Ok(out)
        })
    }

    async fn ask_tile(&self, a: &Ask) -> Got {
        let now = self.now();
        let failed = |why: &str| Got { time: now, trouble: Some(why.into()), ..Default::default() };
        let (Some(url), Some(at)) = (question(&a.tile, now), origin(&a.tile)) else { return failed("There's nothing to ask.") };
        let token = match &a.sealed {
            None => None,
            Some(s) => match self.unsealed(&format!("tile {} {} {} {at}", a.landscape, a.dashboard, a.tile.id), s) {
                Ok(Some(t)) => Some(t),
                _ => return failed("The server can't read the secret any more. Give it again."),
            },
        };
        match self.config.asks.ask(&url, token.as_ref().map(|t| t.as_str()), None, "application/json", MOST_ANSWER).await {
            Ok(p) if p.cut => failed("The answer is larger than 1 MB."),
            Ok(p) if (200..300).contains(&p.status) => answer(&a.tile, &String::from_utf8_lossy(&p.body), now),
            // Prometheus says what's wrong with a question along with that
            Ok(p) if p.status == 400 || p.status == 422 => {
                let g = answer(&a.tile, &String::from_utf8_lossy(&p.body), now);
                if matches!(a.tile.known(), Some(Source::Prometheus { .. })) && g.trouble.is_some() { g } else { failed(&format!("It answered with {}.", p.status)) }
            }
            Ok(p) if matches!(p.status, 401 | 403) => failed("It wants a secret, or another one."),
            Ok(p) => failed(&format!("It answered with {}.", p.status)),
            Err(Refused::NoAddress) => failed("The address isn't found, or whoever runs this server doesn't let it be asked there."),
            Err(Refused::TooSlow) => failed("It takes too long to answer."),
            Err(_) => failed("Nobody answers there."),
        }
    }

    fn asked_tile(&self, a: &Ask, g: &Got) -> Result<()> {
        let now = self.now();
        let other = self.store.all(|t| {
            let seen: i64 = t.query_row("SELECT seen FROM dashboards_of WHERE landscape = ?", [&a.landscape], |r| r.get(0)).optional()?.unwrap_or_default();
            let due = now + if now - seen < LOOKED { OFTEN } else { SELDOM };
            let q = "UPDATE tile_answers SET body = ?, due = ?, taken = NULL WHERE landscape = ? AND dashboard = ? AND tile = ? AND asks = ?";
            Ok(t.execute(q, params![serde_json::to_string(g)?, due, a.landscape, a.dashboard, a.tile.id, a.asks])? > 0)
        })?;
        if other {
            self.hub.tell(&a.landscape, "dashboards", json!({ "id": a.dashboard, "tile": a.tile.id, "answer": g }), None);
        }
        Ok(())
    }

    // ------------------------------------------------------------------------- day by day

    /// Notes today's numbers of the landscapes that have dashboards, once. Gives of how many.
    pub fn note_numbers(&self) -> Result<usize> {
        let now = self.now();
        let today = day_of(now);
        let due: Vec<Id> = {
            let db = self.store.db();
            let q = "SELECT x.landscape FROM dashboards_of x JOIN landscapes l ON l.id = x.landscape WHERE (x.noted IS NULL OR x.noted <> ?) AND l.deleted IS NULL AND EXISTS (SELECT 1 FROM dashboards d WHERE d.landscape = x.landscape) ORDER BY x.landscape LIMIT 100";
            db.prepare_cached(q)?.query_map([&today], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        for l in &due {
            if let Err(e) = self.note_numbers_of(l, now, &today) {
                eprintln!("numbers of {l}: {e}");
                // it's tried again tomorrow, and doesn't keep others from theirs
                self.store.db().execute("UPDATE dashboards_of SET noted = ? WHERE landscape = ?", params![today, l])?;
            }
        }
        Ok(due.len())
    }

    fn note_numbers_of(&self, landscape: &str, now: i64, today: &str) -> Result<()> {
        let tiles = to_keep(&all(&self.store.db(), landscape)?);
        let all = self.own_numbers(landscape, tiles.iter().map(|x| &x.1), now)?;
        let mut out: Vec<(String, f64)> = vec![];
        for ((what, t), said) in tiles.iter().zip(all) {
            let n = match said {
                Some(s) => s.number,
                None => {
                    let b: Option<Option<String>> = self.store.db().query_row("SELECT body FROM tile_answers WHERE landscape = ? AND tile = ? AND asks = ?", params![landscape, t.id, asks(t)], |r| r.get(0)).optional()?;
                    b.flatten().and_then(|b| serde_json::from_str::<Got>(&b).ok()).filter(|g| g.trouble.is_none() && now - g.time < DAY).and_then(|g| g.number)
                }
            };
            out.extend(n.filter(|n| n.is_finite()).map(|n| (what.clone(), n)));
        }
        self.store.all(|t| {
            for (what, n) in &out {
                t.prepare_cached("INSERT INTO numbers_kept (landscape, what, day, value) VALUES (?, ?, ?, ?) ON CONFLICT (landscape, what, day) DO UPDATE SET value = excluded.value")?.execute(params![landscape, what, today, n])?;
            }
            t.execute("DELETE FROM numbers_kept WHERE landscape = ? AND day < ?", params![landscape, day_of(now - MOST_POINTS as i64 * DAY)])?;
            // one from outside that wasn't asked yet is noted in a while, if it's asked at all
            let q = "SELECT count(*) FROM tile_answers a JOIN landscapes l ON l.id = a.landscape JOIN organizations o ON o.id = l.organization WHERE a.landscape = ? AND a.body IS NULL AND COALESCE(o.settings -> 'integrations', 'false') <> 'false'";
            let waits = tiles.iter().any(|(w, t)| t.is_outside() && !out.iter().any(|o| o.0 == *w)) && t.query_row(q, [landscape], |r| r.get::<_, i64>(0))? > 0;
            if !waits {
                t.execute("UPDATE dashboards_of SET noted = ? WHERE landscape = ?", params![today, landscape])?;
            }
            Ok(())
        })
    }

    /// Works out the landscape's own numbers for some tiles. Nothing for one that's about something else.
    pub fn own_numbers<'a>(&self, landscape: &str, tiles: impl Iterator<Item = &'a Tile>, now: i64) -> Result<Vec<Option<Said>>> {
        let tiles: Vec<&Tile> = tiles.collect();
        let of = |f: &dyn Fn(Measure) -> bool| tiles.iter().any(|t| matches!(t.known(), Some(Source::Own { measure, .. }) if f(*measure)));
        let m: Model = self.hub.look(landscape, |l| l.project().model.clone())?;
        let releases = if of(&|m| m.is_of_delivery() || m == Measure::Runs) { self.last_releases(landscape, crate::delivery::AT_ONCE)?.0 } else { vec![] };
        let looks = if of(&|m| matches!(m, Measure::Runs | Measure::Ready)) { self.looks(landscape)? } else { vec![] };
        let tasks = if of(&|m| m == Measure::Tasks) { self.threads(landscape)? } else { vec![] };
        let shared = crate::library::verdicts(&self.store.db(), landscape)?;
        let g = Graph::new(&m);
        let f = Facts { model: &m, graph: &g, releases: &releases, looks: &looks, tasks: Some(&tasks), shared: &shared, now, today: day_of(now) };
        Ok(tiles.iter().map(|t| t.known().filter(|s| matches!(s, Source::Own { .. })).map(|s| own(&f, s))).collect())
    }

    /// The dashboards that a link may have, with what their tiles show of what's in it. What's from elsewhere, or about more than the model, isn't there at all.
    pub fn dashboards_in_link(&self, landscape: &str, m: &Model, whole: bool, name: &dyn Fn(&str) -> Option<String>, note: &dyn Fn(&str) -> Value) -> Result<Vec<Value>> {
        let mut l = all(&self.store.db(), landscape)?;
        l.retain(|d| d.in_links);
        let g = Graph::new(m);
        let shared = Default::default();
        // what only holds things together in there isn't counted, nor what's only named on a line
        let mut seen = m.clone();
        seen.objects.retain(|i, _| name(i).is_some());
        let f = Facts { model: &seen, graph: &g, releases: &[], looks: &[], tasks: None, shared: &shared, now: self.now(), today: String::new() };
        let mut out = vec![];
        for d in l {
            let mut tiles = vec![];
            for mut t in d.tiles {
                let what = match t.known().cloned() {
                    Some(Source::Note { text }) => json!({ "kind": "note", "text": note(&text) }),
                    Some(Source::Own { measure, domain, .. }) if matches!(measure, Measure::Objects | Measure::Connections | Measure::Findings) => {
                        // one that isn't in the link can't be named in it either
                        if domain.as_ref().is_some_and(|d| !m.domains.contains_key(d)) {
                            continue;
                        }
                        let mut said = match measure {
                            Measure::Findings => dashboards::found(m, &g, domain.as_deref(), &|o| name(o).is_some()),
                            _ => own(&f, &Source::Own { measure, domain: domain.clone(), environment: None, weeks: None }),
                        };
                        if whole && t.show == Show::Line && let Some(k) = t.kept_as() {
                            let now = said.number.map(|n| (f.now, n));
                            said.past = dashboards::with_now(&kept(&self.store.db(), landscape, &k)?, now);
                        }
                        let mut v = dashboards::told(&t, &said);
                        for l in v["lines"].as_array_mut().into_iter().flatten() {
                            let id = l["object"].as_str().and_then(name);
                            l["object"] = json!(id);
                        }
                        v["kind"] = json!("own");
                        v["measure"] = json!(measure);
                        v["domain"] = json!(domain.map(|d| m.domains[&d].name.clone()));
                        v
                    }
                    _ => continue,
                };
                t.source = AnySource::Newer(Value::Null);
                let title = excalidraw_rs::architecture::redacted(&t.title);
                tiles.push((t, title, what));
            }
            // what's left moves together
            let mut places: Vec<Tile> = tiles.iter().map(|x| x.0.clone()).collect();
            dashboards::arrange(&mut places, None);
            let tiles: Vec<Value> = dashboards::in_order(&places).into_iter().map(|i| {
                let (t, title, what) = (&places[i], &tiles[i].1, &tiles[i].2);
                json!({ "title": title, "x": t.x, "y": t.y, "w": t.w, "h": t.h, "show": t.show, "said": what })
            }).collect();
            if !tiles.is_empty() {
                out.push(json!({ "name": excalidraw_rs::architecture::redacted(&d.name), "tiles": tiles }));
            }
        }
        Ok(out)
    }
}

/// Only a person who looks after the landscape has the server ask somewhere.
fn may_ask(t: &Connection, c: &Caller, user: &str) -> Result<()> {
    if c.check(Right::Manage).is_err() {
        return Err(Error::NotAllowed("Only an admin has the server ask other programs.".into()));
    }
    people_only(t, user, "Only a person has the server ask other programs.")?;
    if c.settings.integrations { Ok(()) } else { Err(Error::Conflict("Let other programs in first, in the settings of the organization.".into())) }
}

fn kept(db: &Connection, landscape: &str, what: &str) -> Result<Vec<(i64, f64)>> {
    let l: Vec<(String, f64)> = db.prepare_cached("SELECT day, value FROM numbers_kept WHERE landscape = ? AND what = ? ORDER BY day")?.query_map([landscape, what], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    Ok(l.into_iter().filter_map(|(d, v)| Some((day_ms(&d)?, v))).collect())
}

fn day_of(now: i64) -> String {
    chrono::DateTime::from_timestamp_millis(now).unwrap_or_default().format("%Y-%m-%d").to_string()
}

/// Begins to ask all that may be asked now, and gives how many these are.
async fn begin(s: &Arc<Service>, going: &mut tokio::task::JoinSet<()>) -> Result<usize> {
    let t = s.clone();
    let all = apart(move || t.take_tiles()).await?;
    let n = all.len();
    for a in all {
        let s = s.clone();
        going.spawn(async move {
            let g = s.ask_tile(&a).await;
            if let Err(e) = apart(move || s.asked_tile(&a, &g)).await {
                eprintln!("a tile that was asked for: {e}");
            }
        });
    }
    Ok(n)
}

/// Asks all that are due and waits for them, and gives how many that were. For tests.
pub async fn ask_due(s: Arc<Service>) -> Result<usize> {
    let mut going = tokio::task::JoinSet::new();
    let n = begin(&s, &mut going).await?;
    while going.join_next().await.is_some() {}
    Ok(n)
}

/// Asks and notes for as long as the server runs.
pub async fn run(s: Arc<Service>) {
    let t = s.clone();
    tokio::spawn(async move {
        loop {
            t.usable().await;
            let u = t.clone();
            if let Err(e) = apart(move || u.note_numbers()).await {
                eprintln!("numbers: {e}");
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
    let mut going = tokio::task::JoinSet::new();
    loop {
        s.usable().await;
        // one that's slow isn't waited for before others are asked
        if let Err(e) = begin(&s, &mut going).await {
            eprintln!("dashboards: {e}");
        }
        while going.try_join_next().is_some() {}
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}

/// Takes the dashboards out of a file that becomes a landscape. Tiles that ask other programs come along only if an admin brings them, as the server would ask.
pub(crate) fn arrived(t: &Connection, landscape: &str, user: &str, p: &Project, now: i64) -> Result<()> {
    let may = caller(t, landscape, user).is_ok_and(|c| may_ask(t, &c, user).is_ok());
    for d in p.dashboards.iter().filter(|d| checked(&d.id).is_ok()).take(MOST_BOARDS) {
        let Ok(mut d) = tidied(d.clone()) else { continue };
        if !may {
            d.tiles.retain(|t| !t.is_outside());
        }
        d.extra.clear();
        (d.created, d.updated) = (now, now);
        write(t, landscape, &d, user, now)?;
    }
    Ok(())
}

/// The same the other way, for a file with all that there is.
pub(crate) fn into_file(s: &Service, landscape: &str, p: &mut Project) -> Result<()> {
    (p.looks, p.dashboards) = (s.looks(landscape)?, all(&s.store.db(), landscape)?);
    Ok(())
}

// --------------------------------------------------------------------------- over HTTP

pub fn api_routes() -> Router<App> {
    Router::new()
        .route("/landscapes/{l}/dashboards", get(list))
        .route("/landscapes/{l}/dashboards/{d}", put(change).delete(remove))
        .route("/landscapes/{l}/dashboards/{d}/ask", post(ask))
        .route("/landscapes/{l}/dashboards/{d}/tiles/{t}/secret", put(secret))
}

async fn list(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        let c = caller(&s.store.db(), &l, &me.user)?;
        c.check(Right::Browse)?;
        let mut k = s.dashboards(&l)?;
        if c.check(Right::Change).is_err() {
            k.secrets.clear();
        }
        Ok(Json(json!(k)))
    }).await
}

async fn change(State(s): State<App>, Who(me): Who, Path((l, d)): Path<(String, String)>, Json(n): Json<Put>) -> Result<Json<Value>> {
    let (l, d) = (checked(&l)?, checked(&d)?);
    apart(move || Ok(Json(json!(s.put_dashboard(&l, &me.user, &d, &n)?)))).await
}

async fn remove(State(s): State<App>, Who(me): Who, Path((l, d)): Path<(String, String)>) -> Result<StatusCode> {
    let (l, d) = (checked(&l)?, checked(&d)?);
    apart(move || s.delete_dashboard(&l, &me.user, &d)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn ask(State(s): State<App>, Who(me): Who, Path((l, d)): Path<(String, String)>) -> Result<StatusCode> {
    let (l, d) = (checked(&l)?, checked(&d)?);
    apart(move || s.ask_dashboard(&l, &me.user, &d)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Secret {
    secret: Option<String>,
}

async fn secret(State(s): State<App>, Who(me): Who, Path((l, d, t)): Path<(String, String, String)>, Json(n): Json<Secret>) -> Result<StatusCode> {
    let (l, d, t) = (checked(&l)?, checked(&d)?, checked(&t)?);
    apart(move || s.set_tile_secret(&l, &me.user, (&d, &t), n.secret.as_deref())).await?;
    Ok(StatusCode::NO_CONTENT)
}
