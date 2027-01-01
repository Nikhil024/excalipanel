//! How it stands with a proposal while people look at it: being worked on, ready, approved, changes asked for. A server keeps it beside the proposal,
//! and the app asks the same here. In a file a proposal is only open, merged or put aside. `docs/architecture/releases-and-reviews.md` has the rules.

use super::ownership::owners;
use super::shared::{Delta, DraftNews};
use super::{Draft, DraftStatus, Id, Model, Project, Record};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// How many approvals can be asked for.
pub const MOST_APPROVALS: u8 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum ProposalState {
    /// Somebody works on it, and nobody has to look yet.
    #[default]
    Working,
    /// Others are to look at it.
    Ready,
    /// Enough did, and nobody wants anything else.
    Approved,
    ChangesAsked,
    Merged,
    /// Put aside without being merged.
    Closed,
}

impl ProposalState {
    pub fn is_open(self) -> bool {
        !matches!(self, ProposalState::Merged | ProposalState::Closed)
    }
}

/// What somebody says after looking at a proposal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", schemars(rename = "ReviewVerdict"))]
pub enum Verdict {
    Approve,
    /// It can't stay as it is.
    AskForChanges,
    /// Neither of the two.
    #[default]
    Comment,
}

/// Something that was said about a proposal, and about which state of it.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", default)]
pub struct Review {
    pub id: Id,
    pub user: Id,
    pub name: String,
    /// Whether it was a program or an assistant. What these say is shown, but no approval of theirs counts.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub program: bool,
    /// Whether they may not look at the landscape any more. Then it's only shown what they said.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
    pub verdict: Verdict,
    pub text: String,
    pub time: i64,
    /// The revision of the proposal that was looked at.
    pub revision: u64,
    /// Whether it still says something about the proposal as it is now.
    pub counts: bool,
}

/// Somebody who was asked to look at it.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", default)]
pub struct Reviewer {
    pub user: Id,
    pub name: String,
    /// Whether they said something about it as it is now.
    pub answered: bool,
}

/// A team that owns something that a proposal changes.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", default)]
pub struct OwnersSay {
    pub team: Id,
    pub name: String,
    /// Whether one of them approved it, or made it.
    pub fine: bool,
}

/// What a landscape asks for before anything changes in it. An admin decides it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", default)]
pub struct Rules {
    /// The model is only changed by merging proposals.
    pub only_proposals: bool,
    /// How many people have to approve one, from 0 to 5.
    pub approvals: u8,
    /// Each team that owns something that's changed has to approve it.
    pub owners: bool,
}

impl Rules {
    /// The rest only makes sense along with the first one.
    pub fn tidy(self) -> Rules {
        if self.only_proposals { Rules { approvals: self.approvals.min(MOST_APPROVALS), ..self } } else { Rules::default() }
    }

    /// Whether somebody has to look at a proposal at all.
    pub fn wants_eyes(&self) -> bool {
        self.only_proposals && (self.approvals > 0 || self.owners)
    }
}

/// All that a server knows of a proposal besides what's in it.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", default)]
pub struct Standing {
    pub draft: Id,
    pub state: ProposalState,
    /// Whether only whoever made it sees it.
    pub private: bool,
    /// Who made or changed it, as far as that's known. None of them can approve it.
    pub makers: Vec<Id>,
    /// Since when it's ready.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready: Option<i64>,
    /// When it was opened again after it was closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub again: Option<i64>,
    /// How many approvals count, and how many there have to be.
    pub approvals: usize,
    pub needed: usize,
    pub asked: Vec<Reviewer>,
    pub owners: Vec<OwnersSay>,
    /// What was said, the first one first.
    pub reviews: Vec<Review>,
    /// Why it can't be merged yet, if that's so. In plain English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
}

/// Those whose approval counts, and those who want something changed. For each person it's the last of the two that they said, and only if it was about
/// the revision there is now. Nobody approves what they made themselves, and nobody decides who isn't there any more.
pub fn voices(reviews: &[Review], makers: &[Id], revision: u64) -> (BTreeSet<Id>, BTreeSet<Id>) {
    let mut last: BTreeMap<&Id, &Review> = BTreeMap::new();
    for r in reviews.iter().filter(|r| r.revision == revision && !r.gone && r.verdict != Verdict::Comment) {
        last.insert(&r.user, r);
    }
    let of = |v: Verdict| last.values().filter(move |r| r.verdict == v).map(|r| r.user.clone());
    (of(Verdict::Approve).filter(|u| !makers.contains(u) && !last[u].program).collect(), of(Verdict::AskForChanges).collect())
}

impl Standing {
    /// Works out the state from what's known. `reviews`, `makers`, `owners` with their people's say, `ready` and `private` are there already.
    pub fn settled(mut self, d: &Draft, rules: &Rules) -> Standing {
        let rules = rules.tidy();
        for r in &mut self.reviews {
            r.counts = r.revision == d.revision && !r.gone && (r.verdict != Verdict::Approve || !r.program && !self.makers.contains(&r.user));
        }
        let (yes, no) = voices(&self.reviews, &self.makers, d.revision);
        for a in &mut self.asked {
            a.answered = self.reviews.iter().any(|r| r.user == a.user && r.revision == d.revision);
        }
        (self.approvals, self.needed) = (yes.len(), usize::from(rules.approvals));
        let missing: Vec<&str> = self.owners.iter().filter(|o| !o.fine).map(|o| o.name.as_str()).collect();
        self.state = match d.status {
            DraftStatus::Merged => ProposalState::Merged,
            DraftStatus::Archived => ProposalState::Closed,
            _ if self.ready.is_none() => ProposalState::Working,
            _ if !no.is_empty() => ProposalState::ChangesAsked,
            _ if yes.len() >= self.needed.max(1) && (!rules.owners || missing.is_empty()) => ProposalState::Approved,
            _ => ProposalState::Ready,
        };
        self.held = match self.state {
            ProposalState::Merged | ProposalState::Closed => None,
            _ if !rules.only_proposals => None,
            _ if !no.is_empty() => Some("Somebody asked for changes.".into()),
            _ if !rules.wants_eyes() => None,
            ProposalState::Working => Some("It isn't ready for review yet.".into()),
            _ if yes.len() < self.needed => Some(format!("It needs {} more {}.", self.needed - yes.len(), if self.needed - yes.len() == 1 { "approval" } else { "approvals" })),
            _ if rules.owners && !missing.is_empty() => Some(format!("Somebody of {} has to approve it, as they own what it changes.", missing.join(" and of "))),
            _ => None,
        };
        self
    }
}

/// The teams that own something of what's changed from one model to another, with how it was, how it is after it, and how it's `now`, as it can be somebody
/// else's by then. A connection is of whoever owns what it goes out of, and a diagram of whoever owns what it looks into, as with locks.
pub fn owners_of(from: &Model, to: &Model, now: &Model) -> BTreeSet<Id> {
    let mut out = BTreeSet::new();
    let mut of = |id: &str| {
        for m in [from, to, now] {
            if let Some(o) = m.objects.get(id) {
                out.extend(owners(m, m.meant(o)).0.into_iter().cloned());
            }
        }
    };
    for c in from.changed_in(to) {
        if super::following::what_counts(&c).is_none() {
            continue;
        }
        for r in [&c.before, &c.after].into_iter().flatten() {
            match r {
                Record::Object(o) => of(&o.id),
                Record::Connection(k) => of(&k.from),
                Record::Diagram(d) => of(&d.scope),
                Record::DiagramGroup(g) => of(&g.scope),
                Record::Flow(f) => {
                    if let Some(d) = to.diagrams.get(&f.diagram).or_else(|| from.diagrams.get(&f.diagram)) {
                        of(&d.scope);
                    }
                }
                _ => {}
            }
        }
    }
    out
}

// ----------------------------------------------------------------- what only its maker sees

/// In `extra` of a proposal: the id of the only one who sees it.
const PRIVATE: &str = "private";
/// The same after others were let see it: when that was, and who saw it before.
const SHOWN: &str = "shown";

pub fn private_to(d: &Draft) -> Option<&str> {
    d.extra.get(PRIVATE).and_then(Value::as_str)
}

pub(super) fn hide(d: &mut Draft, user: &str) {
    d.extra.insert(PRIVATE.into(), json!(user));
}

/// Lets everybody see it. Tells whether they couldn't before.
pub(super) fn reveal(d: &mut Draft, time: i64) -> bool {
    let Some(was) = d.extra.remove(PRIVATE) else { return false };
    d.extra.insert(SHOWN.into(), json!({ "time": time, "to": was }));
    true
}

/// Has it be another time that it was shown at.
pub(super) fn shown_at(d: &mut Draft, time: i64) {
    if let Some(v) = d.extra.get_mut(SHOWN).filter(|v| v.is_object()) {
        v["time"] = json!(time);
    }
}

fn is_for(d: &Draft, user: Option<&str>) -> bool {
    private_to(d).is_none_or(|u| Some(u) == user)
}

/// What somebody gets to see of a project, if that isn't all of it. Without a user it's what everybody does.
pub fn seen_by(p: &Project, user: Option<&str>) -> Option<Project> {
    if p.drafts.iter().all(|d| is_for(d, user)) {
        return None;
    }
    let mut p = p.clone();
    p.drafts.retain(|d| is_for(d, user));
    Some(p)
}

/// What somebody is told of a change.
#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    All,
    /// This in place of it, without what isn't for them.
    Some(Box<Delta>),
    /// It has something that they never heard of until now, so they have to begin with all there is.
    Anew,
}

pub fn told_to(d: &Delta, user: Option<&str>) -> Told {
    fn of(n: &DraftNews) -> Option<&Draft> {
        match n {
            DraftNews::New(d, _) | DraftNews::Changed(d, _) => Some(d),
            DraftNews::Gone(_) => None,
        }
    }
    // something else can be done to it within the same millisecond
    let said = |x: &Draft| d.journal.iter().any(|e| e.op == "merge" || e.op == "draft" && e.subject.as_ref().is_some_and(|s| s.id == x.id));
    let first = |x: &Draft| x.extra.get(SHOWN).is_some_and(|v| v["time"].as_i64() == Some(d.time) && v["to"].as_str() != user) && said(x);
    if d.drafts.iter().filter_map(of).any(first) {
        return Told::Anew;
    }
    let known = |n: &DraftNews| match n {
        DraftNews::Gone(id) => d.hidden.get(id).is_none_or(|u| Some(&**u) == user),
        n => of(n).is_none_or(|x| is_for(x, user)),
    };
    if d.drafts.iter().all(known) {
        return Told::All;
    }
    let drafts = d.drafts.iter().filter(|n| known(n)).cloned().collect();
    let mut d = Delta { drafts, ..d.clone() };
    d.hidden.retain(|_, u| Some(&**u) == user);
    if d.is_empty() {
        // that somebody works on something is as much as nobody else is to know, and not who
        (d.author, d.request) = (String::new(), Id::new());
    }
    Told::Some(Box::new(d))
}

pub fn is_private(p: &Project, draft: &str) -> bool {
    p.drafts.iter().any(|d| d.id == draft && private_to(d).is_some())
}
