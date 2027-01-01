//! What was done, how much of it, and searching. All of it is of the landscapes that a key can see, and what's elsewhere isn't even counted.

use super::call::by_time;
use super::{Answer, Call, Operation, op};
use crate::activity::Found;
use crate::error::{Error, Result};
use crate::logs::{ByType, Counted, Done, Entity, Event, Single, Wanted, event_id};
use crate::policy::Right;
use axum::http::Method;
use excalidraw_rs::architecture::search::Target;
use excalidraw_rs::architecture::{Id, history, plain_name};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// In which days. Without any it's all there was.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct Days {
    /// The first day, such as `2027-01-31`. Days are those of the server.
    from: Option<String>,
    /// The last day, which is counted too.
    to: Option<String>,
}

/// Which records, by what was done to them in some days.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichRecords {
    #[serde(flatten)]
    days: Days,
    /// This kind of record, such as `object` or `diagram`.
    kind: Option<String>,
    /// This record.
    record: Option<Id>,
}

/// Which events. Without any of these it's all of them.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichEvents {
    /// Those that touched it, if it's about records.
    #[serde(flatten)]
    records: WhichRecords,
    /// What a person or a key did.
    by: Option<Id>,
    deed: Option<Done>,
}

/// The same in all landscapes. What each operation knows of it is looked at before.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichOfAll {
    #[serde(flatten)]
    events: WhichEvents,
    /// Only those of this one.
    landscape: Option<Id>,
}

/// An event with how much of each kind it touched.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct EventDetails {
    #[serde(flatten)]
    event: Event,
    kinds: Vec<Counted>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct Words {
    /// All of them have to be in the name of something and what it's in.
    text: String,
}

#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum FoundKind {
    Domain,
    Object,
    Connection,
    Diagram,
    Flow,
    /// A step of a flow.
    Step,
    Decision,
    /// A place where things run.
    Environment,
    Contract,
    Channel,
    Document,
}

/// Something that was found by its name.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct Hit {
    landscape: Id,
    /// What the landscape is called.
    within: String,
    kind: FoundKind,
    id: Id,
    name: String,
    /// What it's in, from the domain down.
    place: String,
    /// The flow that a step is of.
    #[serde(skip_serializing_if = "Option::is_none")]
    flow: Option<Id>,
    /// The proposal that a diagram is another one in.
    #[serde(skip_serializing_if = "Option::is_none")]
    draft: Option<Id>,
}

fn hit(f: Found) -> (String, Hit) {
    let (rank, order) = f.hit.rank;
    let (kind, id, flow, draft) = match f.hit.target {
        Target::Domain(i) => (FoundKind::Domain, i, None, None),
        Target::Object(i) => (FoundKind::Object, i, None, None),
        Target::Connection(i) => (FoundKind::Connection, i, None, None),
        Target::Diagram(i) => (FoundKind::Diagram, i, None, None),
        Target::Flow(i) => (FoundKind::Flow, i, None, None),
        Target::Step { flow, step } => (FoundKind::Step, step, Some(flow), None),
        Target::Decision(i) => (FoundKind::Decision, i, None, None),
        Target::Environment(i) => (FoundKind::Environment, i, None, None),
        Target::Contract(i) => (FoundKind::Contract, i, None, None),
        Target::Channel(i) => (FoundKind::Channel, i, None, None),
        Target::Document(i) => (FoundKind::Document, i, None, None),
        // these are beside the model, and have a search of their own
        Target::Memory(_) => unreachable!("only the model is looked through"),
        Target::Draft { draft, diagram } => (FoundKind::Diagram, diagram, None, Some(draft)),
    };
    let key = format!("{rank}{order}\n{}\n{}\n{id}\n{}{}", plain_name(&f.hit.name), f.landscape, flow.as_deref().unwrap_or_default(), draft.as_deref().unwrap_or_default());
    (key, Hit { landscape: f.landscape, within: f.within, kind, id, name: f.hit.name, place: f.hit.place, flow, draft })
}

fn search(c: &Call, one: Option<&str>) -> Result<Answer> {
    let w: Words = c.query()?;
    if w.text.trim().is_empty() {
        return Err(Error::Bad("There's nothing to look for.".into()));
    }
    c.page(c.s.search(&c.key.organization, &c.key.id, &w.text, one, usize::MAX)?.into_iter().map(hit))
}

/// The landscape in the address, if the key may look at it.
fn landscape(c: &Call) -> Result<Id> {
    let l = c.id("landscape")?;
    c.may(&l, Right::Browse)?;
    Ok(l)
}

/// The organization in the address. For a key there's only its own.
fn organization(c: &Call) -> Result<Id> {
    let o = c.id("organization")?;
    if o == c.key.organization { Ok(o) } else { Err(Error::NotFound) }
}

impl WhichOfAll {
    fn wanted(self) -> Result<Wanted> {
        let WhichEvents { records: WhichRecords { days, kind, record }, by, deed } = self.events;
        let kind = kind.map(|k| history::kind_from(&k).ok_or_else(|| Error::Bad(format!("There's no kind of record that's called {k}.")))).transpose()?;
        Ok(Wanted { from: days.from, to: days.to, by, deed, kind, record })
    }
}

fn events(c: &Call, one: Option<&str>) -> Result<Answer> {
    let (limit, after) = c.paging()?;
    let wrong = || Error::Bad("The cursor isn't one of a page before.".into());
    let before = after.map(|a| {
        let mut p = a.split('\n');
        let (Some(time), Some(l), Some(seq), None) = (p.next(), p.next(), p.next(), p.next()) else { return Err(wrong()) };
        Ok((time.parse::<i64>().map_err(|_| wrong())?, l.to_string(), seq.parse::<u64>().map_err(|_| wrong())?))
    }).transpose()?;
    let all = c.s.events(&c.key.organization, &c.key.id, one, &c.query::<WhichOfAll>()?.wanted()?, before, limit + 1)?;
    c.page_back(all.into_iter().map(|e| (by_time(e.time, &format!("{}\n{:012}", e.landscape, e.revision)), e)))
}

fn event(c: &Call, landscape: &str, seq: u64) -> Result<Answer> {
    let (event, kinds) = c.s.event(landscape, &c.key.id, seq)?;
    Answer::json(EventDetails { event, kinds })
}

fn by_type(c: &Call, one: Option<&str>) -> Result<Answer> {
    Answer::json(c.s.deeds_by_type(&c.key.organization, &c.key.id, one, &c.query::<WhichOfAll>()?.wanted()?)?)
}

fn by_entity(c: &Call, one: Option<&str>) -> Result<Answer> {
    let all = c.s.deeds_by_entity(&c.key.organization, &c.key.id, one, &c.query::<WhichOfAll>()?.wanted()?)?;
    c.page(all.into_iter().map(|e| (format!("{:012}\n{}\n{}\n{}", 999_999_999_999u64.saturating_sub(e.changes), e.landscape, e.kind, e.id), e)))
}

pub fn operations() -> Vec<Operation> {
    vec![
        // --------------------------------------------------------------- of a landscape
        op(Method::GET, "/landscapes/{landscape}/history", "history.list", "Lists what was done to a landscape, the latest first").like(&["landscapes/logs/list"]).query::<WhichEvents>().lists::<Event>()
            .does(|c| events(c, Some(&landscape(c)?))),
        op(Method::GET, "/landscapes/{landscape}/history/{event}", "history.get", "Gives something that was done to a landscape, with how much of each kind it touched").like(&["landscapes/logs/get"]).gives::<EventDetails>()
            .does(|c| {
                let (l, e) = (landscape(c)?, c.id("event")?);
                event(c, &l, event_of(&l, &e)?)
            }),
        op(Method::GET, "/landscapes/{landscape}/history/{event}/changes", "history.changes", "Lists what was changed by it one by one, with what was there before").like(&["landscapes/logs/list-children"]).lists::<Single>()
            .does(|c| {
                let (l, e) = (landscape(c)?, c.id("event")?);
                let all = c.s.singles(&l, &c.key.id, event_of(&l, &e)?)?;
                c.page(all.into_iter().enumerate().map(|(i, s)| (format!("{i:09}"), s)))
            }),
        op(Method::GET, "/landscapes/{landscape}/statistics/by-type", "statistics.byType", "Counts what was done to a landscape by what kind of deed it was, and by kind of record").like(&["landscapes/logs/stats/by-type"])
            .query::<Days>().gives::<ByType>()
            .does(|c| by_type(c, Some(&landscape(c)?))),
        op(Method::GET, "/landscapes/{landscape}/statistics/by-entity", "statistics.byEntity", "Lists the records that were changed, those with the most changes first").like(&["landscapes/logs/stats/by-entity"])
            .query::<WhichRecords>().lists::<Entity>()
            .does(|c| by_entity(c, Some(&landscape(c)?))),
        op(Method::GET, "/landscapes/{landscape}/search", "search.landscape", "Finds things in a landscape by name, the best first").like(&["landscapes/search"]).query::<Words>().lists::<Hit>()
            .does(|c| search(c, Some(&landscape(c)?))),
        // --------------------------------------------------------------- of all of them
        op(Method::GET, "/organizations/{organization}/history", "organizationHistory.list", "Lists what was done to all landscapes that the key is for, the latest first").like(&["organizations/logs/list"])
            .query::<WhichOfAll>().lists::<Event>()
            .does(|c| {
                organization(c)?;
                events(c, c.query::<WhichOfAll>()?.landscape.as_deref())
            }),
        op(Method::GET, "/organizations/{organization}/history/{event}", "organizationHistory.get", "Gives something that was done to one of them").like(&["organizations/logs/get"]).gives::<EventDetails>()
            .does(|c| {
                organization(c)?;
                let e = c.id("event")?;
                let (l, seq) = event_id(&e)?;
                event(c, l, seq)
            }),
        op(Method::GET, "/organizations/{organization}/statistics/by-type", "organizationStatistics.byType", "Counts what was done to all landscapes that the key is for").like(&["organizations/logs/stats/by-type"])
            .query::<Days>().gives::<ByType>()
            .does(|c| {
                organization(c)?;
                by_type(c, None)
            }),
        op(Method::GET, "/organizations/{organization}/statistics/by-entity", "organizationStatistics.byEntity", "Lists the records that were changed in all of them, those with the most changes first")
            .like(&["organizations/logs/stats/by-entity"]).query::<WhichRecords>().lists::<Entity>()
            .does(|c| {
                organization(c)?;
                by_entity(c, None)
            }),
        op(Method::GET, "/search", "search.all", "Finds things by name in all landscapes that the key is for, the best first").like(&["landscapes/search"]).query::<Words>().lists::<Hit>()
            .does(|c| search(c, None)),
    ]
}

/// The number of an event of a landscape. One of another landscape isn't there.
fn event_of(landscape: &str, id: &str) -> Result<u64> {
    let (l, seq) = event_id(id)?;
    if l == landscape { Ok(seq) } else { Err(Error::NotFound) }
}
