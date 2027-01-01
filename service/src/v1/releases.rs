//! What was brought where, for pipelines that tell of it and for programs that ask. A key that's only for telling of releases can add them and change
//! those that it told of, and nothing else.

use super::{Answer, Call, Operation, op};
use crate::delivery::{NewRelease, ReleaseFields};
use crate::error::{Error, Result, checked};
use crate::policy::Right;
use axum::http::Method;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use excalidraw_rs::architecture::delivery::{About, Counted, Missing, Named, Release, ReleaseStatus, SPANS, Whereabouts, along_with, called, main_environment, numbers, of_team};
use excalidraw_rs::architecture::{Id, Model};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which releases. Without any of these it's all of them.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichRelease {
    /// The id of an environment.
    environment: Option<Id>,
    status: Option<ReleaseStatus>,
    /// Those that brought this object, by its id.
    object: Option<Id>,
}

/// What's live of something somewhere.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct LiveRelease {
    object: Named,
    environment: Named,
    release: Release,
    /// How many newer versions of it are live elsewhere.
    behind: usize,
}

/// What the numbers are about.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichNumbers {
    /// The id of an environment. Without it the one that's called live or production, or else the first one.
    environment: Option<Id>,
    /// Only what brought this object, what it's in, or something in it.
    object: Option<Id>,
    /// Only what brought something that this team owns.
    team: Option<Id>,
    /// How long back it goes: 4, 13, 26 or 52. Without it 13.
    weeks: Option<i64>,
}

/// One of the four. Either there's a value, or why there's none.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct Figure {
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    missing: Option<Missing>,
    /// How many releases it was worked out from.
    of: usize,
}

/// What there was in a part of the time.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct TimeSlice {
    from: i64,
    until: i64,
    /// How many came to an end: they went live, or failed.
    ended: usize,
    live: usize,
    /// How many failed or were taken back.
    wrong: usize,
    /// In milliseconds, in the middle. Missing if none says it.
    #[serde(skip_serializing_if = "Option::is_none")]
    lead_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_to_right: Option<i64>,
}

impl From<&Counted> for TimeSlice {
    fn from(c: &Counted) -> Self {
        TimeSlice { from: c.from, until: c.until, ended: c.ended, live: c.live, wrong: c.wrong, lead_time: c.lead, time_to_right: c.mended }
    }
}

/// Four numbers about how things are brought to an environment.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct DeliveryNumbers {
    environment: Named,
    weeks: i64,
    /// How many days are counted. It's less than the weeks have if the first release that's known is younger.
    days: f64,
    /// How many went live in a week.
    per_week: Figure,
    /// Milliseconds from the commit until it's live, in the middle.
    lead_time: Figure,
    /// The part that failed or was taken back, from 0 to 1.
    change_failure_rate: Figure,
    /// Milliseconds from going wrong until it was right again, in the middle.
    time_to_right: Figure,
    /// The same time in parts, the first one first.
    parts: Vec<TimeSlice>,
}

fn id(c: &Call) -> Result<Id> {
    c.id("landscape")
}

/// What was sent has no more in it than it says.
fn list(c: &Call) -> Result<Answer> {
    let (l, w) = (id(c)?, c.query::<WhichRelease>()?);
    c.may(&l, Right::Browse)?;
    let (limit, after) = c.paging()?;
    let wrong = || Error::Bad("The cursor isn't one of a page before.".into());
    let mut before = after.map(|a| a.split_once('\n').and_then(|(t, i)| Some((t.parse::<i64>().ok()?, Id::from(i)))).ok_or_else(wrong)).transpose()?;
    let (mut items, mut more) = (vec![], true);
    // those of one object are looked for among all
    while items.len() <= limit && more {
        let (some, rest) = c.s.releases_of(&l, w.environment.as_deref(), w.status, before.clone(), if w.object.is_some() { 1000 } else { limit + 1 })?;
        before = some.last().map(|r| (r.time, r.id.clone()));
        more = rest && before.is_some();
        items.extend(some.into_iter().filter(|r| w.object.as_ref().is_none_or(|o| r.objects.iter().any(|x| x.id == *o))));
    }
    let next = (items.len() > limit).then(|| URL_SAFE_NO_PAD.encode(format!("{}\n{}", items[limit - 1].time, items[limit - 1].id)));
    items.truncate(limit);
    Answer::json(super::Page { items, next })
}

fn live(c: &Call) -> Result<Answer> {
    let l = id(c)?;
    let (m, _) = c.look(&l, |p| Ok(p.model.clone()))?;
    let all = c.s.last_releases(&l, crate::delivery::AT_ONCE)?.0;
    let w = Whereabouts::of(&all);
    let mut out = vec![];
    for o in w.objects(&m) {
        for e in m.environments_in_order() {
            let at = w.at(&o, &e.id);
            if let Some(i) = at.live {
                let named = |id: &Id, name: &str| Named::of(id.clone(), name);
                let object = named(&o, &m.path_of(&o));
                out.push((format!("{}\n{o}\n{}", object.name.to_lowercase(), e.id), LiveRelease { object, environment: named(&e.id, &e.name), release: all[i].clone(), behind: at.behind }));
            }
        }
    }
    c.page(out)
}

fn four(c: &Call) -> Result<Answer> {
    let (l, w) = (id(c)?, c.query::<WhichNumbers>()?);
    let weeks = w.weeks.unwrap_or(13);
    if !SPANS.iter().any(|s| s.0 == weeks) {
        return Err(Error::Bad("There are 4, 13, 26 or 52 weeks.".into()));
    }
    let (m, _) = c.look(&l, |p| Ok::<Model, Error>(p.model.clone()))?;
    let environment = match &w.environment {
        Some(e) if m.environments.contains_key(e) => e.clone(),
        Some(_) => return Err(Error::NotFound),
        None => main_environment(&m).ok_or_else(|| Error::Conflict("This landscape has no environments yet.".into()))?,
    };
    let object = w.object.as_ref().map(|o| if m.objects.contains_key(o) { Ok(along_with(&m, o)) } else { Err(Error::NotFound) }).transpose()?;
    let team = w.team.as_ref().map(|t| if m.teams.contains_key(t) { Ok(of_team(&m, t)) } else { Err(Error::NotFound) }).transpose()?;
    let objects = match (object, team) {
        (Some(a), Some(b)) => Some(a.intersection(&b).cloned().collect()),
        (a, b) => a.or(b),
    };
    let all = c.s.releases_of(&l, Some(&environment), None, None, crate::delivery::MOST as usize)?.0;
    let n = numbers(&m, &all, &About { environment: environment.clone(), objects, until: c.s.now(), weeks });
    let figure = |v: std::result::Result<f64, Missing>, of: usize| Figure { value: v.ok(), missing: v.err(), of };
    let x = &n.whole;
    Answer::json(DeliveryNumbers {
        environment: Named::of(environment.clone(), called(&m, &Named::of(environment.clone(), ""))),
        weeks,
        days: n.days,
        per_week: figure(n.often(), x.live),
        lead_time: figure(n.lead().map(|v| v as f64), x.lead_of),
        change_failure_rate: figure(n.wrong(), x.ended),
        time_to_right: figure(n.mended().map(|v| v as f64), x.mended_of),
        parts: n.parts.iter().map(Into::into).collect(),
    })
}

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/releases", "releases.list", "Lists what was brought where, the last one first").query::<WhichRelease>().lists::<Release>().does(list),
        op(Method::GET, "/landscapes/{landscape}/releases/{release}", "releases.get", "Gives a release").gives::<Release>().does(|c| {
            let l = id(c)?;
            c.may(&l, Right::Browse)?;
            Answer::json(c.s.release(&l, &c.id("release")?)?)
        }),
        op(Method::POST, "/landscapes/{landscape}/releases", "releases.create", "Tells that something was brought to an environment, or is about to be").beside().reports()
            .body::<NewRelease>().gives::<Release>().does(|c| {
                let (l, n) = (id(c)?, c.body::<NewRelease>()?);
                let own = match &n.id {
                    Some(i) => checked(i).map_err(|_| Error::Bad("An id has up to 64 letters, digits, - and _.".into()))?,
                    None => c.new_id(),
                };
                Answer::made(c.s.add_release(&l, &c.key.id, own, &n)?)
            }),
        op(Method::PATCH, "/landscapes/{landscape}/releases/{release}", "releases.update", "Changes a release, such as from under way to live").beside().reports()
            .body::<ReleaseFields>().gives::<Release>().does(|c| Answer::json(c.s.change_release(&id(c)?, &c.key.id, &c.id("release")?, &c.body()?)?)),
        op(Method::DELETE, "/landscapes/{landscape}/releases/{release}", "releases.delete", "Deletes a release, as if nobody had told of it").beside()
            .does(|c| c.s.delete_release(&id(c)?, &c.key.id, &c.id("release")?).map(|()| Answer::Nothing)),
        op(Method::GET, "/landscapes/{landscape}/live-releases", "releases.live", "Lists what's live of each thing in each environment").lists::<LiveRelease>().does(live),
        op(Method::GET, "/landscapes/{landscape}/delivery", "delivery.get", "Gives four numbers about how things are brought to an environment").query::<WhichNumbers>().gives::<DeliveryNumbers>().does(four),
    ]
}
