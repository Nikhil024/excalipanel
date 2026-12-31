//! What's worth a look in how a landscape is put together, for programs that check it, such as in a pipeline.

use super::{Operation, op};
use crate::error::{Error, Result};
use axum::http::Method;
use excalidraw_rs::architecture::findings::{self, Rule, Severity};
use excalidraw_rs::architecture::{Graph, Id, Kind, Model};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which findings. Without any it's all of them but for those that people left as they are.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct WhichFinding {
    /// Only those about something in this domain.
    domain: Option<Id>,
    /// Only those that are at least as severe.
    severity: Option<Severity>,
    /// Only what this rule finds.
    rule: Option<Rule>,
    /// `true` has those too that people left as they are, and `false` leaves them out.
    left: Option<bool>,
}

#[derive(Serialize, JsonSchema)]
struct Part {
    id: Id,
    name: String,
}

/// Why somebody left it as it is.
#[derive(Serialize, JsonSchema)]
struct LeftAsItIs {
    reason: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    author: String,
    /// In milliseconds since 1970.
    time: i64,
}

/// Something that's worth a look. It's worked out by fixed rules from the model, so asking again gives the same.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Finding {
    /// Stays the same for as long as it's about the same.
    key: String,
    rule: Rule,
    severity: Severity,
    /// What was found, in one line.
    title: String,
    /// Why it's as severe as that.
    why: String,
    /// What one can do about it.
    advice: String,
    /// The objects it's about, the most important first. For a ring these are its things in their order.
    objects: Vec<Part>,
    connections: Vec<Id>,
    /// How many there are of what's counted, and from how many on it's found. Only of rules with a limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
    /// The channel that it's about, if it's about one.
    #[serde(skip_serializing_if = "Option::is_none")]
    channel: Option<Part>,
    /// Who looks after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    team: Option<Part>,
    #[serde(skip_serializing_if = "Option::is_none")]
    left: Option<LeftAsItIs>,
}

fn told(m: &Model, f: findings::Finding) -> Finding {
    let part = |kind: Kind, id: &Id| Part { id: id.clone(), name: m.name_of(kind, id) };
    let counted = f.is_counted();
    Finding {
        rule: f.rule,
        severity: f.severity,
        title: f.title(m).plain(),
        why: f.why.plain(),
        advice: f.advice().plain(),
        objects: f.objects.iter().map(|o| part(Kind::Object, o)).collect(),
        count: counted.then_some(f.count),
        limit: counted.then_some(f.limit),
        channel: f.channel.as_ref().map(|c| part(Kind::Channel, c)),
        team: f.team.as_ref().map(|t| part(Kind::Team, t)),
        left: f.left.map(|l| LeftAsItIs { reason: l.reason, author: l.author, time: l.time }),
        connections: f.connections,
        key: f.key,
    }
}

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/findings", "findings.list", "Lists what's worth a look in how a landscape is put together, the most severe first")
            .query::<WhichFinding>().lists::<Finding>().at().does(|c| {
                let w: WhichFinding = c.query()?;
                let (all, seq) = c.model(&c.id("landscape")?, |m| -> Result<_> {
                    if w.domain.as_ref().is_some_and(|d| !m.domains.contains_key(d)) {
                        return Err(Error::NotFound);
                    }
                    let mut all = findings::findings(m, &Graph::new(m), w.domain.as_deref());
                    all.retain(|f| w.severity.is_none_or(|s| f.severity <= s) && w.rule.is_none_or(|r| f.rule == r) && (f.left.is_none() || w.left == Some(true)));
                    // each has a place of its own that stays where it is if something is found between two pages
                    let place = |f: &findings::Finding| format!("{} {:02} {:06} {}", f.severity as usize, f.rule as usize, 999_999 - f.count.min(999_999), f.key);
                    Ok(all.into_iter().map(|f| (place(&f), told(m, f))).collect::<Vec<_>>())
                })?;
                Ok(c.page(all)?.of_revision(seq))
            }),
    ]
}
