//! What runs in clusters, for those that tell of it and for programs that ask how that is against the model. A key that only
//! tells of releases can tell of this as well, and reads nothing.

use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result};
use crate::policy::Right;
use crate::running::NewLook;
use axum::http::Method;
use excalidraw_rs::architecture::runs::{self, Look, against};
use excalidraw_rs::architecture::{Id, Model};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichRuns {
    /// The id or the name of an environment. Without it the one that's called live or production, or else the first one.
    environment: Option<String>,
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

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/runs", "runs.list", "Lists what was found running, one for each cluster in an environment").lists::<Look>().does(list),
        op(Method::PUT, "/landscapes/{landscape}/runs", "runs.tell", "Tells what runs in a cluster. What it told before is replaced").beside().reports().most(8).body::<NewLook>().gives::<Look>()
            .does(|c| Answer::json(c.s.tell_runs(&landscape(c)?, &c.key.id, c.body()?)?)),
        op(Method::DELETE, "/landscapes/{landscape}/runs/{look}", "runs.delete", "Forgets what was found in a cluster").beside()
            .does(|c| c.s.forget_runs(&landscape(c)?, &c.key.id, &c.id("look")?).map(|()| Answer::Nothing)),
        op(Method::GET, "/landscapes/{landscape}/runs/against", "runs.against", "Holds what runs against an environment: what's only there, only in the model, or different").query::<WhichRuns>().gives::<runs::Told>().does(compared),
    ]
}
