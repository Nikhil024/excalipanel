//! A look back at a year (E09): how much was looked at and changed in the landscapes that somebody may see, and what of it was theirs. There's
//! only one where the organization wants that, for people who asked for it themselves. It names nobody else, and nobody else gets to see it.
//!
//! What's looked at is only known by day for a while, see `activity`. When that's put together, only how many there were in the year is kept,
//! and by whom only of people who asked for it.

use crate::activity::day_of;
use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::orgs::{role, settings_of};
use crate::Service;
use crate::sql::{Connection, OptionalExtension, params};
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};

pub const TABLES: &str = "
CREATE TABLE years (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, year INTEGER NOT NULL, what TEXT NOT NULL, user TEXT NOT NULL, count INTEGER NOT NULL,
  PRIMARY KEY (landscape, year, what, user)
) STRICT;
";

/// The first and the last day of a year, counted as `day_of` does.
fn days_of(year: i32) -> Option<(i64, i64)> {
    use chrono::Datelike;
    let day = |y, m, d| Some(chrono::NaiveDate::from_ymd_opt(y, m, d)?.num_days_from_ce() as i64 - 719_163);
    Some((day(year, 1, 1)?, day(year, 12, 31)?))
}

fn year_of(day: i64) -> i32 {
    use chrono::Datelike;
    chrono::NaiveDate::from_num_days_from_ce_opt((day + 719_163) as i32).map_or(0, |d| d.year())
}

/// Whether somebody asked for it.
fn wants(db: &Connection, user: &str) -> Result<bool> {
    let p: String = db.query_row("SELECT preferences FROM users WHERE id = ?", [user], |r| r.get(0))?;
    Ok(serde_json::from_str::<Value>(&p).unwrap_or_default()["recap"] == true)
}

/// Keeps how much there was in each year of what's about to be put together, before the days are gone.
pub(crate) fn keep_years(t: &Connection, before: i64) -> Result<()> {
    let q = "SELECT a.landscape, a.day, a.what, CASE WHEN u.preferences -> 'recap' = 'true' THEN a.user ELSE '' END, sum(a.count) FROM activity a LEFT JOIN users u ON u.id = a.user
        WHERE a.day < ? AND a.day <> 0 GROUP BY 1, 2, 3, 4";
    let rows: Vec<(String, i64, String, String, i64)> = t.prepare_cached(q)?.query_map([before], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?.collect::<rusqlite::Result<_>>()?;
    for (l, day, what, user, n) in rows {
        let q = "INSERT INTO years (landscape, year, what, user, count) VALUES (?, ?, ?, ?, ?) ON CONFLICT (landscape, year, what, user) DO UPDATE SET count = years.count + excluded.count";
        t.execute(q, params![l, year_of(day), what, user, n])?;
    }
    Ok(())
}

/// Notes since when it's counted, once. What a version before this one had put together already isn't in it.
pub(crate) fn begins(t: &Connection, now: i64) -> Result<()> {
    let was: bool = t.query_row("SELECT EXISTS (SELECT 1 FROM activity WHERE day = 0)", [], |r| r.get(0))?;
    let since = if was { day_of(now) - crate::activity::DAYS + 1 } else { 0 };
    t.execute("INSERT OR IGNORE INTO about (key, value) VALUES ('years-since', ?)", [since.to_string()])?;
    Ok(())
}

/// Whoever doesn't want it any more isn't in there any more either, only that somebody did it.
pub(crate) fn forget_whose(t: &Connection, user: &str) -> Result<()> {
    let q = "INSERT INTO years (landscape, year, what, user, count) SELECT landscape, year, what, '', count FROM years WHERE user = ? ON CONFLICT (landscape, year, what, user) DO UPDATE SET count = years.count + excluded.count";
    t.execute(q, [user])?;
    t.execute("DELETE FROM years WHERE user = ?", [user])?;
    Ok(())
}

impl Service {
    pub fn recap(&self, organization: &str, user: &str, year: i32) -> Result<Value> {
        {
            let db = self.store.db();
            role(&db, organization, user)?;
            // as if there were no such thing, for whoever didn't ask for it
            if !settings_of(&db, organization)?.recap || !wants(&db, user)? {
                return Err(Error::NotFound);
            }
        }
        let (from, to) = days_of(year).filter(|d| d.0 <= day_of(self.now())).ok_or_else(|| Error::Bad("That year hasn't begun.".into()))?;
        let landscapes = self.seen_landscapes(organization, user, None)?;
        for l in &landscapes {
            self.count_changes(&l.id)?;
        }
        let db = self.store.db();
        let (mut all, mut mine, mut each) = ([0i64; 2], [0i64; 2], vec![]);
        for l in &landscapes {
            let mut here = [0i64; 2];
            for (i, what) in ["view", "change"].into_iter().enumerate() {
                let q = "SELECT coalesce(sum(n), 0), coalesce(sum(n) FILTER (WHERE user = ?5), 0) FROM (
                    SELECT count AS n, user FROM activity WHERE landscape = ?1 AND what = ?2 AND day BETWEEN ?3 AND ?4
                    UNION ALL SELECT count, user FROM years WHERE landscape = ?1 AND what = ?2 AND year = ?6)";
                let (n, m): (i64, i64) = db.prepare_cached(q)?.query_row(params![l.id, what, from, to, user, year], |r| Ok((r.get(0)?, r.get(1)?)))?;
                here[i] = n;
                all[i] += n;
                mine[i] += m;
            }
            if here != [0, 0] {
                each.push((here, l));
            }
        }
        each.sort_by_key(|(h, l)| (std::cmp::Reverse((h[1], h[0])), l.name.clone()));
        let since: i64 = db.query_row("SELECT value FROM about WHERE key = 'years-since'", [], |r| r.get::<_, String>(0)).optional()?.and_then(|s| s.parse().ok()).unwrap_or(0);
        let since = (since > from).then(|| chrono::DateTime::from_timestamp(since * 24 * 60 * 60, 0).unwrap_or_default().format("%Y-%m-%d").to_string());
        let two = |n: [i64; 2]| json!({ "views": n[0], "changes": n[1] });
        Ok(json!({
            "year": year, "since": since, "over": day_of(self.now()) > to, "all": two(all), "yours": two(mine),
            "landscapes": each.iter().map(|(h, l)| json!({ "id": l.id, "name": l.name, "views": h[0], "changes": h[1] })).collect::<Vec<_>>(),
        }))
    }
}

pub fn routes() -> Router<App> {
    Router::new().route("/organizations/{o}/recap", get(recap))
}

#[derive(Deserialize)]
struct Of {
    year: i32,
}

async fn recap(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Query(q): Query<Of>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || s.recap(&o, &me.user, q.year).map(Json)).await
}
