//! How it stands with proposals, what's said about them, what a landscape asks for before it's changed, and tasks.

use super::call::by_time;
use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result, checked};
use crate::policy::Right;
use crate::reviews::NewReview;
use axum::http::Method;
use excalidraw_rs::architecture::Id;
use excalidraw_rs::architecture::review::{Review, Rules, Standing, Verdict};
use excalidraw_rs::architecture::talk::{Task, by_day};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Whether others are to look at a proposal, and who's asked to.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReviewFields {
    /// `false` says that it's being worked on again.
    ready: Option<bool>,
    /// People to ask who aren't asked yet, by their ids from `/readers`.
    ask: Option<Vec<Id>>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SayReview {
    id: Option<Id>,
    /// An approval of a program is shown, but it doesn't count: only people approve.
    verdict: Verdict,
    /// Markdown. It can only be left out with an approval.
    #[serde(default)]
    text: String,
    /// The `revision` of the proposal that was looked at, as in `reviewed.draft` of the proposal. If it was changed since, nothing is said.
    revision: u64,
}

/// Which tasks. Without any of these it's all of them.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichTask {
    done: Option<bool>,
    /// Whose they are, by the id of the person.
    to: Option<Id>,
    /// Only those until this day, such as 2027-01-31.
    until: Option<String>,
    object: Option<Id>,
}

/// A comment that somebody has something to do about.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct TaskInfo {
    /// The id of the comment.
    comment: Id,
    task: Task,
    /// What it's on is called this.
    about: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    object: Option<Id>,
    diagram: Id,
    text: String,
    done: bool,
}

/// The landscape and the proposal in the address, for a key that may look at them.
fn of(c: &Call) -> Result<(Id, Id)> {
    let (l, d) = (c.id("landscape")?, c.id("draft")?);
    c.may(&l, Right::Browse)?;
    Ok((l, d))
}

/// Proposals that only their makers see aren't there for programs.
fn standing(c: &Call, l: &str, d: &str) -> Result<Standing> {
    c.s.standings(l, &c.key.id)?.1.into_iter().find(|s| s.draft == d).ok_or(Error::NotFound)
}

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/drafts/{draft}/review", "reviews.state", "Gives how it stands with a proposal: its state, who's asked, and what's still missing").gives::<Standing>()
            .does(|c| {
                let (l, d) = of(c)?;
                Answer::json(standing(c, &l, &d)?)
            }),
        op(Method::PATCH, "/landscapes/{landscape}/drafts/{draft}/review", "reviews.ask", "Says that a proposal is ready for review, and asks people to look at it").beside().body::<ReviewFields>().gives::<Standing>()
            .does(|c| {
                let ((l, d), n) = (of(c)?, c.body::<ReviewFields>()?);
                let mut s = standing(c, &l, &d)?;
                if let Some(r) = n.ready {
                    s = c.s.set_ready(&l, &c.key.id, &d, r)?;
                }
                for u in n.ask.iter().flatten() {
                    let u = checked(u).map_err(|_| Error::Bad("There's no such person.".into()))?;
                    s = c.s.ask_reviewer(&l, &c.key.id, &d, &u, true)?;
                }
                Answer::json(s)
            }),
        op(Method::GET, "/landscapes/{landscape}/drafts/{draft}/reviews", "reviews.list", "Lists what was said about a proposal, the first one first").lists::<Review>()
            .does(|c| {
                let (l, d) = of(c)?;
                // several can be from the same moment
                c.page(standing(c, &l, &d)?.reviews.into_iter().enumerate().map(|(i, r)| (by_time(r.time, &format!("{i:06}")), r)))
            }),
        op(Method::POST, "/landscapes/{landscape}/drafts/{draft}/reviews", "reviews.create", "Says something about a proposal, and whether it can be merged as it is").beside().body::<SayReview>().gives::<Review>()
            .does(|c| {
                let ((l, d), n) = (of(c)?, c.body::<SayReview>()?);
                let id = n.id.map_or_else(|| Ok(c.new_id()), |i| checked(&i).map_err(|_| Error::Bad("An id has up to 64 letters, digits, - and _.".into())))?;
                let s = c.s.review(&l, &c.key.id, &d, &NewReview { id: id.clone(), verdict: n.verdict, text: n.text, revision: n.revision })?;
                Answer::made(s.reviews.into_iter().find(|r| r.id == id).ok_or(Error::NotFound)?)
            }),
        op(Method::GET, "/landscapes/{landscape}/review-rules", "reviewRules.get", "Gives what a landscape asks for before anything changes in it. Only people who are admins decide that, in the app").gives::<Rules>()
            .does(|c| {
                let l = c.id("landscape")?;
                c.may(&l, Right::Browse)?;
                Answer::json(crate::reviews::rules_of(&c.s.store.db(), &l)?)
            }),
        op(Method::GET, "/landscapes/{landscape}/tasks", "tasks.list", "Lists comments that somebody has something to do about, by their day. They're changed as comments").query::<WhichTask>().lists::<TaskInfo>()
            .does(|c| {
                let (l, w) = (c.id("landscape")?, c.query::<WhichTask>()?);
                c.may(&l, Right::Browse)?;
                let until = w.until.as_deref().map(|d| excalidraw_rs::architecture::talk::day(d).ok_or_else(|| Error::Bad("The day is written as in 2027-01-31.".into()))).transpose()?;
                let mut all = vec![];
                for t in c.s.threads(&l)? {
                    let Some(k) = t.task.clone() else { continue };
                    let done = t.resolved.is_some();
                    let fits = w.done.is_none_or(|x| x == done) && w.to.as_ref().is_none_or(|u| k.to.as_ref() == Some(u)) && w.object.as_ref().is_none_or(|o| t.anchor.object.as_ref() == Some(o))
                        && until.as_ref().is_none_or(|u| k.day.as_ref().is_some_and(|d| d <= u));
                    if fits {
                        let b = by_day(&t);
                        let at = format!("{}{}{}\n{:020}\n{}", u8::from(b.0), u8::from(b.1), b.2, b.3, b.4);
                        let text = t.messages.first().map(|m| m.text.clone()).unwrap_or_default();
                        all.push((at, TaskInfo { comment: t.id, task: k, about: t.about, object: t.anchor.object, diagram: t.anchor.diagram, text, done }));
                    }
                }
                c.page(all)
            }),
    ]
}
