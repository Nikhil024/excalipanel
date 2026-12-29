//! What was decided, what's proposed, and how things once were: decisions, drafts, versions, and going back to one.

use super::call::by_time;
use super::records;
use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result};
use crate::hub::MOST_MISSED;
use crate::keys::Level;
use crate::orgs::admin;
use crate::policy::Right;
use axum::http::Method;
use excalidraw_rs::architecture::history::{How, differences, kind_id};
use excalidraw_rs::architecture::merge::{Choices, Clash, Conflict, Merged, Side, Spot, merge};
use excalidraw_rs::architecture::shared::{Deed, Delta, DraftNews, VersionNews, to_list};
use excalidraw_rs::architecture::{Code, Command, Decision, DecisionStatus, Draft, DraftStatus, FieldChange, Id, JournalEntry, Kind, Link, Model, Record, Version, plain_name};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

// ------------------------------------------------------------------------------ decisions

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichDecision {
    /// Words in it.
    text: Option<String>,
    status: Option<DecisionStatus>,
    /// An object that it's about.
    object: Option<Id>,
    /// A diagram that it's about.
    diagram: Option<Id>,
}

/// It starts as a draft.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewDecision {
    id: Option<Id>,
    title: String,
    #[serde(default)]
    summary: String,
    /// Markdown, and so are the next two.
    #[serde(default)]
    context: String,
    #[serde(default)]
    decision: String,
    #[serde(default)]
    notes: String,
    /// The day it was made, as in 2026-12-29. Without it it's today.
    date: Option<String>,
    /// Without it it's what the key is called.
    author: Option<String>,
    #[serde(default)]
    links: Vec<Link>,
    #[serde(default)]
    objects: Vec<Id>,
    #[serde(default)]
    diagrams: Vec<Id>,
    /// Proposals.
    #[serde(default)]
    drafts: Vec<Id>,
    /// Earlier decisions.
    #[serde(default)]
    decisions: Vec<Id>,
}

/// Once it's accepted, only its status can change, to `superseded` or `deprecated`.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct DecisionFields {
    title: Option<String>,
    status: Option<DecisionStatus>,
    summary: Option<String>,
    context: Option<String>,
    decision: Option<String>,
    notes: Option<String>,
    date: Option<String>,
    author: Option<String>,
    links: Option<Vec<Link>>,
    objects: Option<Vec<Id>>,
    diagrams: Option<Vec<Id>>,
    drafts: Option<Vec<Id>>,
    decisions: Option<Vec<Id>>,
    /// Along with `accepted`: the accepted decisions that it takes the place of. They become `superseded` in the same step, and are linked.
    supersedes: Option<Vec<Id>>,
}

/// The ways that the app has. An accepted decision never goes back.
fn leads(from: DecisionStatus, to: DecisionStatus) -> bool {
    use DecisionStatus::*;
    from == to || matches!((from, to), (Draft, Accepted | Rejected) | (Rejected, Draft) | (Accepted, Superseded | Deprecated))
}

fn day(d: &str) -> Result<()> {
    let fine = d.len() == 10 && chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok();
    if fine { Ok(()) } else { Err(Error::Bad("The date has to be like 2026-12-29.".into())) }
}

fn status_word(s: DecisionStatus) -> String {
    crate::orgs::word(s)
}

fn decide(c: &Call) -> Result<Answer> {
    let (l, id, mut fields, n) = (c.id("landscape")?, c.id("decision")?, c.fields::<DecisionFields>()?, c.body::<DecisionFields>()?);
    n.date.as_deref().map_or(Ok(()), day)?;
    fields.remove("supersedes");
    let before = n.supersedes.unwrap_or_default();
    if !before.is_empty() && n.status != Some(DecisionStatus::Accepted) {
        return Err(Error::Bad("Only a decision that's accepted takes the place of others.".into()));
    }
    let label = n.status.map_or("Change a decision".into(), |s| format!("Mark a decision as {}", status_word(s)));
    c.change(&l, &label, |m| {
        let now = m.decisions.get(&id).ok_or(Error::NotFound)?;
        // null is a draft again
        let to = if fields.contains_key("status") { n.status.unwrap_or_default() } else { now.status };
        if !leads(now.status, to) {
            return Err(Error::Conflict(format!("“{}” is {}, and can't become {}.", now.title, status_word(now.status), status_word(to))));
        }
        if !before.is_empty() {
            let mut all = n.decisions.clone().unwrap_or_else(|| now.decisions.clone());
            let more: Vec<Id> = before.iter().filter(|b| !all.contains(b)).cloned().collect();
            all.extend(more);
            fields.insert("decisions".into(), json!(all));
        }
        let mut out = vec![Command::Patch { kind: Kind::Decision, id: id.clone(), fields }];
        for b in &before {
            let old = m.decisions.get(b).filter(|_| *b != id).ok_or_else(|| Error::Bad(format!("There's no other decision {b}.")))?;
            if old.status != DecisionStatus::Accepted {
                return Err(Error::Conflict(format!("“{}” is {}, so nothing can take its place.", old.title, status_word(old.status))));
            }
            out.push(Command::Patch { kind: Kind::Decision, id: b.clone(), fields: [("status".to_string(), json!(DecisionStatus::Superseded))].into_iter().collect() });
        }
        Ok(out)
    })?;
    let (v, r) = records::after(c, &l, Kind::Decision, &id)?;
    Ok(Answer::json(v)?.of_revision(r))
}

fn new_decision(c: &Call) -> Result<Answer> {
    let (l, n) = (c.id("landscape")?, c.body::<NewDecision>()?);
    n.date.as_deref().map_or(Ok(()), day)?;
    let author = match n.author.clone() {
        Some(a) => a,
        None => c.may(&l, Right::Change)?.name,
    };
    let today = chrono::DateTime::from_timestamp_millis(c.s.now()).unwrap_or_default().format("%Y-%m-%d").to_string();
    records::create(c, Kind::Decision, n.id.as_deref(), &format!("Add decision {}", n.title), |m, id| {
        // if somebody else adds one at the same time, one of them gets the next
        let number = m.decisions.values().map(|d| d.number).max().unwrap_or(0) + 1;
        let n = n.clone();
        let d = Decision {
            id, number, title: n.title, summary: n.summary, context: n.context, decision: n.decision, notes: n.notes, date: n.date.or(Some(today)), author, links: n.links,
            objects: n.objects, diagrams: n.diagrams, drafts: n.drafts, decisions: n.decisions, ..Default::default()
        };
        Ok(vec![Command::Put { record: Record::Decision(d.into()) }])
    })
}

fn decision_operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/decisions", "decisions.list", "Lists decisions by number").like(&["adrs/list"]).query::<WhichDecision>().lists::<Decision>().at().does(|c| {
            let (l, w) = (c.id("landscape")?, c.query::<WhichDecision>()?);
            let text = plain_name(w.text.as_deref().unwrap_or_default());
            let fits = |d: &Decision| {
                w.status.is_none_or(|s| d.status == s)
                    && w.object.as_ref().is_none_or(|o| d.objects.contains(o))
                    && w.diagram.as_ref().is_none_or(|x| d.diagrams.contains(x))
                    && [&d.title, &d.summary, &d.context, &d.decision, &d.notes].iter().any(|t| plain_name(t).contains(&text))
            };
            let (all, r) = c.model(&l, |m| Ok(m.decisions.values().filter(|d| fits(d)).cloned().collect::<Vec<_>>()))?;
            Ok(c.page(all.into_iter().map(|d| (by_time(d.number.into(), &d.id), records::Kept(d))))?.of_revision(r))
        }),
        op(Method::GET, "/landscapes/{landscape}/decisions/{decision}", "decisions.get", "Gives a decision").like(&["adrs/get"]).gives::<Decision>().at()
            .does(|c| records::get(c, Kind::Decision, "decision")),
        op(Method::POST, "/landscapes/{landscape}/decisions", "decisions.create", "Adds a decision, as a draft").like(&["adrs/create"]).body::<NewDecision>().gives::<Decision>().at().does(new_decision),
        op(Method::PATCH, "/landscapes/{landscape}/decisions/{decision}", "decisions.update", "Changes some fields of a decision, or accepts, rejects or supersedes it").like(&["adrs/update"])
            .body::<DecisionFields>().gives::<Decision>().at().does(decide),
        op(Method::DELETE, "/landscapes/{landscape}/decisions/{decision}", "decisions.delete", "Deletes a decision that wasn't accepted").like(&["adrs/delete"]).at()
            .does(|c| records::delete(c, Kind::Decision, "decision", "Delete a decision")),
    ]
}

// --------------------------------------------------------------------- what somebody had seen

/// Whoever sends the revision that they had seen is refused if something that they go by was changed since. For a change of the model the
/// server looks at each field. What's in here is only done as a whole.
fn unchanged(c: &Call, landscape: &str, now: u64, about: impl Fn(&Delta) -> bool) -> Result<()> {
    let Some(seen) = c.expected()?.filter(|s| *s < now) else { return Ok(()) };
    let since = c.s.store.changes_after(landscape, seen, MOST_MISSED)?.ok_or(Error::Behind)?;
    if since.iter().any(about) { Err(Error::Conflict("Somebody changed this since. Look at it again.".into())) } else { Ok(()) }
}

fn model_changed(d: &Delta) -> bool {
    !d.changes.is_empty()
}

fn is_of_draft(d: &Delta, id: &str) -> bool {
    d.drafts.iter().any(|n| match n {
        DraftNews::New(x, _) | DraftNews::Changed(x, _) => x.id == id,
        DraftNews::Gone(x) => x == id,
    })
}

fn is_of_version(d: &Delta, id: &str) -> bool {
    d.versions.iter().any(|n| match n {
        VersionNews::New(x, _) => x.id == id,
        VersionNews::Described { id: x, .. } | VersionNews::Gone(x) => x == id,
    })
}

fn given_id(c: &Call, id: Option<Id>) -> Result<Id> {
    match id {
        Some(i) => crate::error::checked(&i).map_err(|_| Error::Bad("An id has up to 64 letters, digits, - and _.".into())),
        None => Ok(c.new_id()),
    }
}

// --------------------------------------------------------------------------------- drafts

/// The revisions that something was looked at. They're those of the model and of the draft, and not the one of the landscape that's in
/// the header `Revision`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Reviewed {
    model: u64,
    draft: u64,
}

/// A proposal. What's in it is read and changed with `?draft=` at the other operations.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct DraftInfo {
    id: Id,
    name: String,
    description: String,
    author: String,
    status: DraftStatus,
    /// Everybody who changed it.
    contributors: Vec<String>,
    created: i64,
    updated: i64,
    /// While it's open: how many conflicts there are with what was changed since.
    #[serde(skip_serializing_if = "Option::is_none")]
    conflicts: Option<usize>,
    /// While it's open: what to send back for merging it, once you've looked at what it changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    reviewed: Option<Reviewed>,
}

/// Which side counts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum DraftSide {
    Draft,
    /// How it is now. For something that the draft adds, that's to leave it out.
    Latest,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum ConflictReason {
    /// Both sides changed it.
    Both,
    /// The draft changes something that was deleted since.
    Gone,
    /// The draft deletes something that was changed or used since.
    Deletes,
    /// The draft accepts a decision whose text was changed since.
    Accepts,
    /// It can't be there as things are now. It can only be left out, with `latest`.
    Invalid,
}

/// Something that has to be decided before a draft can be merged.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct DraftConflict {
    kind: String,
    id: Id,
    /// Empty if it's about all of it.
    field: String,
    /// What it's called.
    name: String,
    why: ConflictReason,
    /// With `invalid`, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    /// What it was when the draft was started, with `both`.
    #[serde(skip_serializing_if = "Option::is_none")]
    base: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    draft: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    latest: Option<Value>,
    /// What was chosen. Missing if it's still to be decided.
    #[serde(skip_serializing_if = "Option::is_none")]
    take: Option<DraftSide>,
}

impl From<Conflict> for DraftConflict {
    fn from(c: Conflict) -> Self {
        let (mut message, mut values) = (None, (None, None, None));
        let why = match c.clash {
            Clash::Both { base, draft, latest } => {
                values = (base, draft, latest);
                ConflictReason::Both
            }
            Clash::Gone => ConflictReason::Gone,
            Clash::Deletes => ConflictReason::Deletes,
            Clash::Accepts => ConflictReason::Accepts,
            Clash::Invalid(e) => {
                message = Some(e.message);
                ConflictReason::Invalid
            }
        };
        let take = c.choice.map(|s| if s == Side::Draft { DraftSide::Draft } else { DraftSide::Latest });
        DraftConflict { kind: kind_id(c.at.kind), id: c.at.id, field: c.at.field, name: c.name, why, message, base: values.0, draft: values.1, latest: values.2, take }
    }
}

#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum ChangeKind {
    Added,
    Changed,
    Removed,
}

/// A record that the draft changes.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct DraftChange {
    kind: String,
    id: Id,
    name: String,
    what: ChangeKind,
    fields: Vec<FieldChange>,
}

/// A proposal with all that it changes.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct DraftDetail {
    #[serde(flatten)]
    info: DraftInfo,
    /// What it changes of how things were when it was started.
    changes: Vec<DraftChange>,
    /// What has to be decided. Empty if it can be merged as it is.
    to_decide: Vec<DraftConflict>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewDraft {
    id: Option<Id>,
    name: String,
    #[serde(default)]
    description: String,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DraftFields {
    name: Option<String>,
    description: Option<String>,
    /// Puts it aside, or takes it up again. One that was merged stays that.
    archived: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichDraft {
    status: Option<DraftStatus>,
}

/// What was decided about a conflict.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DraftChoice {
    #[schemars(with = "String")]
    kind: Kind,
    id: Id,
    #[serde(default)]
    field: String,
    take: DraftSide,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DraftMerge {
    /// As they were in the draft that you looked at. If something was changed since, it isn't merged.
    reviewed: Reviewed,
    /// One for each of `toDecide`.
    #[serde(default)]
    choices: Vec<DraftChoice>,
    /// Only tells what would be left to decide with these choices. One can lead to another.
    #[serde(default)]
    preview: bool,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct MergedDraft {
    merged: bool,
    /// All conflicts, with what was chosen for them.
    conflicts: Vec<DraftConflict>,
    /// What's kept of how things are after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<VersionInfo>,
}

/// Something that's only worked out if it's on the page that was asked for.
struct Later<F>(F);

impl<T: Serialize, F: Fn() -> T> Serialize for Later<F> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        (self.0)().serialize(s)
    }
}

fn told(d: &Draft, open: Option<(&Merged, Reviewed)>) -> DraftInfo {
    DraftInfo {
        id: d.id.clone(), name: d.name.clone(), description: d.description.clone(), author: d.author.clone(), status: d.status, contributors: d.contributors.clone(), created: d.created, updated: d.updated,
        conflicts: open.map(|o| o.0.conflicts.len()), reviewed: open.map(|o| o.1),
    }
}

/// A draft with how things are now. Both are copies, so that nobody waits while they're compared.
struct Proposal {
    draft: Draft,
    model: Model,
    revision: u64,
}

impl Proposal {
    fn of(c: &Call, l: &str, id: &str) -> Result<(Proposal, u64)> {
        c.look(l, |p| {
            let d = p.drafts.iter().find(|d| d.id == id).ok_or(Error::NotFound)?;
            Ok(Proposal { draft: d.clone(), model: p.model.clone(), revision: p.revision })
        })
    }

    fn reviewed(&self) -> Reviewed {
        Reviewed { model: self.revision, draft: self.draft.revision }
    }

    /// What merging it would make of how things are now, if it can still be merged.
    fn merged(&self) -> Option<Merged> {
        (self.draft.status == DraftStatus::InProgress).then(|| merge(&self.draft, &self.model, &Choices::new()))
    }

    fn info(&self) -> DraftInfo {
        let open = self.merged();
        told(&self.draft, open.as_ref().map(|m| (m, self.reviewed())))
    }

    fn detail(&self) -> DraftDetail {
        let open = self.merged();
        let info = told(&self.draft, open.as_ref().map(|m| (m, self.reviewed())));
        let changes = differences(&self.draft.base, &self.draft.model).into_iter().map(|d| {
            let what = match d.how {
                How::Added => ChangeKind::Added,
                How::Changed => ChangeKind::Changed,
                How::Removed => ChangeKind::Removed,
            };
            DraftChange { kind: kind_id(d.kind), id: d.id, name: d.name, what, fields: d.fields }
        });
        DraftDetail { info, changes: changes.collect(), to_decide: open.into_iter().flat_map(|m| m.conflicts).map(Into::into).collect() }
    }
}

fn list_drafts(c: &Call) -> Result<Answer> {
    let (l, w) = (c.id("landscape")?, c.query::<WhichDraft>()?);
    let ((all, model, revision), r) = c.look(&l, |p| Ok((p.drafts.iter().filter(|d| w.status.is_none_or(|s| d.status == s)).cloned().collect::<Vec<_>>(), p.model.clone(), p.revision)))?;
    let all = all.into_iter().map(|draft| {
        let (at, x) = (by_time(draft.created, &draft.id), Proposal { draft, model: model.clone(), revision });
        (at, Later(move || x.info()))
    });
    Ok(c.page_back(all)?.of_revision(r))
}

fn change_draft(c: &Call) -> Result<Answer> {
    let (l, id, given, n) = (c.id("landscape")?, c.id("draft")?, c.fields::<DraftFields>()?, c.body::<DraftFields>()?);
    c.may(&l, Right::Change)?;
    let (x, mut seq) = Proposal::of(c, &l, &id)?;
    unchanged(c, &l, seq, |d| is_of_draft(d, &id))?;
    // before anything is done, so that it isn't only done by half
    if n.archived.is_some() && x.draft.status == DraftStatus::Merged {
        return Err(Error::Conflict("This proposal was merged already.".into()));
    }
    if given.contains_key("name") || given.contains_key("description") {
        let name = if given.contains_key("name") { n.name.unwrap_or_default() } else { x.draft.name };
        let description = if given.contains_key("description") { n.description.unwrap_or_default() } else { x.draft.description };
        seq = c.ask(&l, seq, Deed::DescribeDraft { draft: id.clone(), name, description })?.seq;
    }
    if let Some(archived) = n.archived {
        // the first half may be done already, so this doesn't begin with that again
        while let Err(e) = c.ask(&l, seq, Deed::ArchiveDraft { draft: id.clone(), archived }) {
            if e != Error::Behind {
                return Err(e);
            }
            seq = Proposal::of(c, &l, &id)?.1;
        }
    }
    let (x, r) = Proposal::of(c, &l, &id)?;
    Ok(Answer::json(x.info())?.of_revision(r))
}

fn merge_draft(c: &Call) -> Result<Answer> {
    let (l, id, n) = (c.id("landscape")?, c.id("draft")?, c.body::<DraftMerge>()?);
    c.may(&l, Right::Change)?;
    let choices: Choices = n.choices.iter().map(|d| (Spot { kind: d.kind, id: d.id.clone(), field: d.field.clone() }, if d.take == DraftSide::Draft { Side::Draft } else { Side::Latest })).collect();
    if choices.len() != n.choices.len() {
        return Err(Error::Bad("Something was decided twice.".into()));
    }
    let (x, seq) = Proposal::of(c, &l, &id)?;
    unchanged(c, &l, seq, |d| model_changed(d) || is_of_draft(d, &id))?;
    let conflicts = |x: &Proposal| merge(&x.draft, &x.model, &choices).conflicts;
    let stale = || Error::Conflict("Something was changed since you looked at it. Look at the draft again.".into());
    if n.preview {
        if x.draft.status != DraftStatus::InProgress {
            return Err(Error::Conflict("This proposal is closed, so it can't be merged.".into()));
        }
        if n.reviewed != x.reviewed() {
            return Err(stale());
        }
        let out = MergedDraft { merged: false, conflicts: conflicts(&x).into_iter().map(Into::into).collect(), version: None };
        return Ok(Answer::json(out)?.of_revision(seq));
    }
    let version = c.new_id();
    let deed = Deed::Merge { id: Some(version.clone()), draft: id.clone(), choices: to_list(&choices), reviewed: (n.reviewed.model, n.reviewed.draft) };
    let done = c.ask(&l, seq, deed).map_err(|e| match e {
        // either it's not what was looked at any more, or not all is decided. That's told by looking again
        Error::Wrong(w) if w.code == Code::Stale => match Proposal::of(c, &l, &id) {
            Ok((x, _)) if x.reviewed() == n.reviewed => Error::Both(conflicts(&x).into_iter().filter(|c| c.choice.is_none()).map(Into::into).collect()),
            _ => stale(),
        },
        Error::Wrong(w) if w.code == Code::ReadOnly && w.id.is_empty() => Error::Conflict(w.message),
        e => e,
    })?;
    let version = done.versions.iter().find_map(|v| match v {
        VersionNews::New(v, _) if v.id == version => Some(VersionInfo::from(&**v)),
        _ => None,
    });
    // they were worked out from what was merged, as it's not merged if anything else was changed
    let out = MergedDraft { merged: true, conflicts: if x.reviewed() == n.reviewed { conflicts(&x).into_iter().map(Into::into).collect() } else { vec![] }, version };
    Ok(Answer::json(out)?.of_revision(done.seq))
}

fn draft_operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/drafts", "drafts.list", "Lists proposals, the latest first").like(&["drafts/list"]).query::<WhichDraft>().lists::<DraftInfo>().does(list_drafts),
        op(Method::GET, "/landscapes/{landscape}/drafts/{draft}", "drafts.get", "Gives a proposal with what it changes, and what has to be decided to merge it").like(&["drafts/get"]).gives::<DraftDetail>()
            .does(|c| {
                let (x, r) = Proposal::of(c, &c.id("landscape")?, &c.id("draft")?)?;
                Ok(Answer::json(x.detail())?.of_revision(r))
            }),
        op(Method::POST, "/landscapes/{landscape}/drafts", "drafts.create", "Starts a proposal from how things are now").like(&["drafts/create"]).body::<NewDraft>().gives::<DraftInfo>().does(|c| {
            let (l, n) = (c.id("landscape")?, c.body::<NewDraft>()?);
            let ((), seq) = c.look(&l, |_| Ok(()))?;
            unchanged(c, &l, seq, model_changed)?;
            let id = given_id(c, n.id)?;
            c.ask(&l, seq, Deed::NewDraft { id: Some(id.clone()), name: n.name, description: n.description })?;
            let (x, r) = Proposal::of(c, &l, &id)?;
            Ok(Answer::made(x.info())?.of_revision(r))
        }),
        op(Method::PATCH, "/landscapes/{landscape}/drafts/{draft}", "drafts.update", "Changes what a proposal is called, or puts it aside").like(&["drafts/update"]).body::<DraftFields>().gives::<DraftInfo>()
            .does(change_draft),
        op(Method::DELETE, "/landscapes/{landscape}/drafts/{draft}", "drafts.delete", "Deletes a proposal. How things are now stays").like(&["drafts/delete"]).does(|c| {
            let (l, id) = (c.id("landscape")?, c.id("draft")?);
            let (_, seq) = Proposal::of(c, &l, &id)?;
            unchanged(c, &l, seq, |d| is_of_draft(d, &id))?;
            c.ask(&l, seq, Deed::DeleteDraft { draft: id })?;
            Ok(Answer::Nothing)
        }),
        op(Method::POST, "/landscapes/{landscape}/drafts/{draft}/merge", "drafts.merge", "Merges a proposal into how things are now, once, and keeps a version of that").like(&["drafts/merge"])
            .body::<DraftMerge>().gives::<MergedDraft>().does(merge_draft),
    ]
}

// ------------------------------------------------------------------------------- versions

/// How things once were. What's in it is read with `?version=` at the other operations, and can't be changed.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct VersionInfo {
    id: Id,
    name: String,
    notes: String,
    author: String,
    time: i64,
    /// The proposal that it's the outcome of.
    #[serde(skip_serializing_if = "Option::is_none")]
    draft: Option<Id>,
    /// The day that it was made for by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    due: Option<String>,
}

impl From<&Version> for VersionInfo {
    fn from(v: &Version) -> Self {
        let of = |k: &str| v.extra.get(k).and_then(Value::as_str).map(String::from);
        VersionInfo { id: v.id.clone(), name: v.name.clone(), notes: v.notes.clone(), author: v.author.clone(), time: v.time, draft: of("draft"), due: of(excalidraw_rs::architecture::FOR) }
    }
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewVersion {
    id: Option<Id>,
    name: String,
    #[serde(default)]
    notes: String,
}

/// Nothing else of a version can change.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct VersionFields {
    name: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NewRevert {
    /// The version to go back to.
    version: Id,
    /// Why. It's kept in the history.
    reason: String,
}

/// Once that somebody went back to a version.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Revert {
    id: Id,
    /// What was done, with the name that the version had then.
    name: String,
    reason: String,
    author: String,
    time: i64,
    /// The version that it went back to. It may be deleted by now. Missing if that wasn't noted yet, as in older landscapes.
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<Id>,
    /// The version of how things were right before it, to undo it with.
    #[serde(skip_serializing_if = "Option::is_none")]
    kept: Option<Id>,
}

fn revert_of(e: &JournalEntry) -> Option<Revert> {
    let of = |k: &str| e.extra.get(k).and_then(Value::as_str).map(String::from);
    (e.op == "revert").then(|| Revert { id: e.id.clone(), name: e.detail.clone(), reason: of("reason").unwrap_or_default(), author: e.author.clone(), time: e.time, version: of("version"), kept: of("kept") })
}

fn version(c: &Call, l: &str, id: &str) -> Result<(VersionInfo, u64)> {
    c.look(l, |p| p.versions.iter().find(|v| v.id == id).map(Into::into).ok_or(Error::NotFound))
}

/// What concerns all of a landscape, or can't be made good again, is only for a key that looks after the whole organization.
fn whole(c: &Call, landscape: &str) -> Result<()> {
    c.may(landscape, Right::Replace)?;
    admin(&c.s.store.db(), &c.key.organization, &c.key.id)
}

fn go_back(c: &Call) -> Result<Answer> {
    let (l, n) = (c.id("landscape")?, c.body::<NewRevert>()?);
    whole(c, &l)?;
    if n.reason.trim().is_empty() {
        return Err(Error::Bad("Going back needs a reason.".into()));
    }
    let (_, seq) = version(c, &l, &n.version).map_err(|e| if e == Error::NotFound { Error::Bad("There's no such version.".into()) } else { e })?;
    unchanged(c, &l, seq, model_changed)?;
    let done = c.ask(&l, seq, Deed::Revert { id: Some(c.new_id()), version: n.version, reason: n.reason })?;
    let made = done.journal.iter().find_map(revert_of);
    let made = made.ok_or_else(|| Error::Conflict("Everything is as it was in that version, so there's nothing to go back to.".into()))?;
    Ok(Answer::made(made)?.of_revision(done.seq))
}

fn version_operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/versions", "versions.list", "Lists versions, the latest first").like(&["versions/list"]).lists::<VersionInfo>().does(|c| {
            let (all, r) = c.look(&c.id("landscape")?, |p| Ok(p.versions.iter().map(|v| (by_time(v.time, &v.id), VersionInfo::from(v))).collect::<Vec<_>>()))?;
            Ok(c.page_back(all)?.of_revision(r))
        }),
        op(Method::GET, "/landscapes/{landscape}/versions/{version}", "versions.get", "Gives what's noted about a version").like(&["versions/get"]).gives::<VersionInfo>().does(|c| {
            let (v, r) = version(c, &c.id("landscape")?, &c.id("version")?)?;
            Ok(Answer::json(v)?.of_revision(r))
        }),
        op(Method::POST, "/landscapes/{landscape}/versions", "versions.create", "Keeps a version of how things are now").like(&["versions/create"]).body::<NewVersion>().gives::<VersionInfo>().does(|c| {
            let (l, n) = (c.id("landscape")?, c.body::<NewVersion>()?);
            let ((), seq) = c.look(&l, |_| Ok(()))?;
            unchanged(c, &l, seq, model_changed)?;
            let id = given_id(c, n.id)?;
            c.ask(&l, seq, Deed::KeepVersion { id: Some(id.clone()), name: n.name, notes: n.notes })?;
            let (v, r) = version(c, &l, &id)?;
            Ok(Answer::made(v)?.of_revision(r))
        }),
        op(Method::PATCH, "/landscapes/{landscape}/versions/{version}", "versions.update", "Changes the name or the notes of a version").like(&["versions/update"]).body::<VersionFields>().gives::<VersionInfo>()
            .does(|c| {
                let (l, id, given, n) = (c.id("landscape")?, c.id("version")?, c.fields::<VersionFields>()?, c.body::<VersionFields>()?);
                let (now, seq) = version(c, &l, &id)?;
                unchanged(c, &l, seq, |d| is_of_version(d, &id))?;
                let name = if given.contains_key("name") { n.name.unwrap_or_default() } else { now.name };
                let notes = if given.contains_key("notes") { n.notes.unwrap_or_default() } else { now.notes };
                c.ask(&l, seq, Deed::DescribeVersion { version: id.clone(), name, notes })?;
                let (v, r) = version(c, &l, &id)?;
                Ok(Answer::json(v)?.of_revision(r))
            }),
        op(Method::DELETE, "/landscapes/{landscape}/versions/{version}", "versions.delete", "Deletes a version for good. Links that show it end").like(&["versions/delete"]).needs(Level::Admin).does(|c| {
            let (l, id) = (c.id("landscape")?, c.id("version")?);
            whole(c, &l)?;
            let (_, seq) = version(c, &l, &id)?;
            unchanged(c, &l, seq, |d| is_of_version(d, &id))?;
            c.ask(&l, seq, Deed::DeleteVersion { version: id })?;
            Ok(Answer::Nothing)
        }),
        op(Method::GET, "/landscapes/{landscape}/reverts", "reverts.list", "Lists when somebody went back to a version, and why. The latest is first").like(&["versions/reverts/list"]).lists::<Revert>().does(|c| {
            let (all, r) = c.look(&c.id("landscape")?, |p| Ok(p.journal.iter().filter_map(revert_of).map(|x| (by_time(x.time, &x.id), x)).collect::<Vec<_>>()))?;
            Ok(c.page_back(all)?.of_revision(r))
        }),
        op(Method::GET, "/landscapes/{landscape}/reverts/{revert}", "reverts.get", "Gives when somebody went back to a version, and why").like(&["versions/reverts/get"]).gives::<Revert>().does(|c| {
            let id = c.id("revert")?;
            let (x, r) = c.look(&c.id("landscape")?, |p| p.journal.iter().find(|e| e.id == id).and_then(revert_of).ok_or(Error::NotFound))?;
            Ok(Answer::json(x)?.of_revision(r))
        }),
        op(Method::POST, "/landscapes/{landscape}/reverts", "reverts.create", "Goes back to a version with all of the landscape. How it is now is kept as a version first").like(&["versions/reverts/create"])
            .needs(Level::Admin).body::<NewRevert>().gives::<Revert>().does(go_back),
    ]
}

pub fn operations() -> Vec<Operation> {
    decision_operations().into_iter().chain(draft_operations()).chain(version_operations()).collect()
}
