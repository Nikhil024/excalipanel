//! What runs in clusters, for those that tell of it and for programs that ask how that is against the model, and dashboards with what they show. A key that
//! only tells of releases can tell of this as well, and reads nothing.

use super::{Answer, Call, Operation, op};
use crate::dashboards::Put;
use crate::error::{Error, Result};
use crate::policy::Right;
use crate::running::NewLook;
use axum::http::Method;
use excalidraw_rs::architecture::dashboards::{Dashboard, Tone, told, tone};
use excalidraw_rs::architecture::runs::{self, Look, against};
use excalidraw_rs::architecture::{Id, Model};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichRuns {
    /// The id or the name of an environment. Without it the one that's called live or production, or else the first one.
    environment: Option<String>,
}

/// What one tile of a dashboard shows now.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct TileValue {
    tile: Id,
    number: Option<f64>,
    /// Whether it's fine, worth a look or bad, by the limits of the tile.
    tone: Option<Tone>,
    /// All of it: also the lines of a list, what it's of how many, and why there's no number.
    value: Value,
}

/// A dashboard as it's to be.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DashboardFields {
    dashboard: Dashboard,
    /// What `updated` said when it was looked at. It's refused if somebody changed it since. Left out for a new one.
    seen: Option<i64>,
}

fn landscape(c: &Call) -> Result<Id> {
    c.id("landscape")
}

fn list(c: &Call) -> Result<Answer> {
    let l = landscape(c)?;
    c.may(&l, Right::Browse)?;
    c.page(c.s.looks(&l)?.into_iter().map(|x| (format!("{}\n{}", x.environment, x.cluster), x)))
}

fn compared(c: &Call) -> Result<Answer> {
    let (l, w) = (landscape(c)?, c.query::<WhichRuns>()?);
    let (m, _) = c.look(&l, |p| Ok::<Model, Error>(p.model.clone()))?;
    let e = match &w.environment {
        Some(e) => excalidraw_rs::architecture::delivery::find_environment(&m, e).map_err(Error::Bad)?.id,
        None => excalidraw_rs::architecture::delivery::main_environment(&m).ok_or_else(|| Error::Conflict("This landscape has no environments yet.".into()))?,
    };
    let a = against(&m, &e, &c.s.looks(&l)?, &c.s.last_releases(&l, crate::delivery::AT_ONCE)?.0);
    Answer::json(runs::told(&m, &e, &a))
}

fn values(c: &Call) -> Result<Answer> {
    let (l, id) = (landscape(c)?, c.id("dashboard")?);
    c.may(&l, Right::Browse)?;
    let k = c.s.dashboards(&l)?;
    let d = k.dashboards.iter().find(|d| d.id == id).ok_or(Error::NotFound)?;
    let own = c.s.own_numbers(&l, d.tiles.iter(), c.s.now())?;
    let all: Vec<TileValue> = d.tiles.iter().zip(own).map(|(t, said)| {
        let said = said.unwrap_or_else(|| excalidraw_rs::architecture::dashboards::outside(t, k.answers.get(&format!("{}/{}", d.id, t.id)), &[]));
        TileValue { tile: t.id.clone(), number: said.number, tone: tone(t, &said), value: told(t, &said) }
    }).collect();
    Answer::json(all)
}

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/runs", "runs.list", "Lists what was found running, one for each cluster in an environment").lists::<Look>().does(list),
        op(Method::PUT, "/landscapes/{landscape}/runs", "runs.tell", "Tells what runs in a cluster. What it told before is replaced").beside().reports().most(8).body::<NewLook>().gives::<Look>()
            .does(|c| Answer::json(c.s.tell_runs(&landscape(c)?, &c.key.id, c.body()?)?)),
        op(Method::DELETE, "/landscapes/{landscape}/runs/{look}", "runs.delete", "Forgets what was found in a cluster").beside()
            .does(|c| c.s.forget_runs(&landscape(c)?, &c.key.id, &c.id("look")?).map(|()| Answer::Nothing)),
        op(Method::GET, "/landscapes/{landscape}/runs/against", "runs.against", "Holds what runs against an environment: what's only there, only in the model, or different").query::<WhichRuns>().gives::<runs::Told>().does(compared),
        op(Method::GET, "/landscapes/{landscape}/dashboards", "dashboards.list", "Lists the dashboards with their tiles").lists::<Dashboard>().does(|c| {
            let l = landscape(c)?;
            c.may(&l, Right::Browse)?;
            c.page(c.s.dashboards(&l)?.dashboards.into_iter().map(|d| (super::call::by_name(&d.name, &d.id), d)))
        }),
        op(Method::GET, "/landscapes/{landscape}/dashboards/{dashboard}/values", "dashboards.values", "Gives what each tile of a dashboard shows now").gives::<Vec<TileValue>>().does(values),
        op(Method::PUT, "/landscapes/{landscape}/dashboards/{dashboard}", "dashboards.put", "Adds a dashboard, or changes it. Only people let a server ask other programs, so tiles that do can only stay as they are").beside()
            .body::<DashboardFields>().gives::<Dashboard>().does(|c| {
                let f: DashboardFields = c.body()?;
                Answer::json(c.s.put_dashboard(&landscape(c)?, &c.key.id, &c.id("dashboard")?, &Put { dashboard: f.dashboard, seen: f.seen })?)
            }),
        op(Method::DELETE, "/landscapes/{landscape}/dashboards/{dashboard}", "dashboards.delete", "Deletes a dashboard with what was asked for it").beside()
            .does(|c| c.s.delete_dashboard(&landscape(c)?, &c.key.id, &c.id("dashboard")?).map(|()| Answer::Nothing)),
    ]
}
