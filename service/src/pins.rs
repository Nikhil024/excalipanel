//! What's pinned in a landscape, for everybody who looks at it (G18). It's kept beside the landscape, as comments are: nothing that's made of
//! a project has any of it, and pinning something is no change of it.

use crate::Service;
use crate::api::{App, apart, on_landscape};
use crate::error::{Error, Result, checked};
use crate::orgs::caller;
use crate::policy::Right;
use crate::sql::{Connection, params};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, Method};
use axum::routing::{get, put};
use axum::{Json, Router};
use excalidraw_rs::architecture::{Id, Model};
use serde::Deserialize;
use serde_json::{Value, json};

pub const TABLES: &str = "
CREATE TABLE pins (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, item TEXT NOT NULL, place INTEGER NOT NULL, user TEXT NOT NULL,
  created INTEGER NOT NULL, PRIMARY KEY (landscape, item)
) STRICT;
";

/// More than this nobody finds anything in.
const MOST: usize = 100;

/// Diagrams and flows by their ids, in the order that somebody put them in.
fn read(db: &Connection, landscape: &str) -> Result<Vec<Id>> {
    let mut q = db.prepare_cached("SELECT item FROM pins WHERE landscape = ? ORDER BY place, item")?;
    Ok(q.query_map([landscape], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

fn is_there(m: &Model, id: &str) -> bool {
    m.diagrams.contains_key(id) || m.flows.contains_key(id)
}

impl Service {
    pub fn pins(&self, landscape: &str) -> Result<Vec<Id>> {
        read(&self.store.db(), landscape)
    }

    /// Looks at who asks, changes the list, and tells it to whoever has the landscape open. Those that are deleted go along the way.
    fn change_pins(&self, landscape: &str, user: &str, f: impl FnOnce(&mut Vec<Id>) -> Result<()>) -> Result<Vec<Id>> {
        let there = |l: &[Id]| self.hub.look(landscape, |x| l.iter().map(|i| is_there(&x.project().model, i)).collect::<Vec<bool>>());
        let now = self.now();
        // outside of what's done as one, as a landscape can take a moment to be read
        let gone: Vec<Id> = {
            let all = self.pins(landscape)?;
            let there = there(&all)?;
            all.into_iter().zip(there).filter(|x| !x.1).map(|x| x.0).collect()
        };
        let all = self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Change)?;
            let was = read(t, landscape)?;
            let mut all: Vec<Id> = was.iter().filter(|i| !gone.contains(i)).cloned().collect();
            f(&mut all)?;
            for i in was.iter().filter(|i| !all.contains(i)) {
                t.execute("DELETE FROM pins WHERE landscape = ? AND item = ?", params![landscape, i])?;
            }
            for (place, i) in all.iter().enumerate() {
                t.execute(
                    "INSERT INTO pins (landscape, item, place, user, created) VALUES (?, ?, ?, ?, ?) ON CONFLICT (landscape, item) DO UPDATE SET place = excluded.place",
                    params![landscape, i, place as i64, user, now],
                )?;
            }
            Ok(all)
        })?;
        self.hub.tell(landscape, "pins", json!(all), None);
        Ok(all)
    }

    /// Pins a diagram or a flow, or moves it. It goes before another one, or to the end.
    pub fn pin(&self, landscape: &str, user: &str, id: &str, before: Option<&str>) -> Result<Vec<Id>> {
        // whoever may not even look isn't told whether it's there
        caller(&self.store.db(), landscape, user)?.check(Right::Change)?;
        if !self.hub.look(landscape, |x| is_there(&x.project().model, id))? {
            return Err(Error::NotFound);
        }
        self.change_pins(landscape, user, |all| {
            if before == Some(id) {
                return Ok(());
            }
            all.retain(|i| i != id);
            if all.len() >= MOST {
                return Err(Error::Conflict(format!("{MOST} are the most that can be pinned.")));
            }
            let at = before.and_then(|b| all.iter().position(|i| i == b)).unwrap_or(all.len());
            all.insert(at, id.into());
            Ok(())
        })
    }

    pub fn unpin(&self, landscape: &str, user: &str, id: &str) -> Result<Vec<Id>> {
        self.change_pins(landscape, user, |all| {
            all.retain(|i| i != id);
            Ok(())
        })
    }
}

pub fn routes() -> Router<App> {
    Router::new().route("/landscapes/{l}/pins", get(all)).route("/landscapes/{l}/pins/{i}", put(pin).delete(unpin))
}

async fn all(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>) -> Result<Json<Value>> {
    on_landscape(&s, &headers, &method, &l, Right::Browse).await?;
    apart(move || Ok(Json(json!(s.pins(&l)?)))).await
}

#[derive(Default, Deserialize)]
struct Where {
    /// The one that it goes before.
    before: Option<Id>,
}

async fn pin(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>, Json(w): Json<Where>) -> Result<Json<Value>> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Change).await?;
    let (i, before) = (checked(&i)?, w.before.as_deref().map(checked).transpose()?);
    apart(move || Ok(Json(json!(s.pin(&l, &me.user, &i, before.as_deref())?)))).await
}

async fn unpin(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>) -> Result<Json<Value>> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Change).await?;
    let i = checked(&i)?;
    apart(move || Ok(Json(json!(s.unpin(&l, &me.user, &i)?)))).await
}
