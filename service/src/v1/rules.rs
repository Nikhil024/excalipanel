//! What somebody wants to be so in a landscape: its rules, what breaks those about the model, and the repositories that things are in.

use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result};
use axum::http::Method;
use excalidraw_rs::architecture::code::{Repository, repository_address};
use excalidraw_rs::architecture::findings::Severity;
use excalidraw_rs::architecture::radar::{Verdict, Verdicts};
use excalidraw_rs::architecture::rules::{Check, Except, Rule, State, check_model, in_order, told::state_word};
use excalidraw_rs::architecture::{Command, Graph, Id, Kind, Model, plain_name};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// A rule with its id.
#[derive(Serialize, JsonSchema)]
#[schemars(rename = "LandscapeRule")]
struct Listed {
    id: Id,
    #[serde(flatten)]
    rule: Rule,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewRule {
    /// Up to 64 letters, digits, `-` and `_`. One is made up without it.
    id: Option<Id>,
    name: String,
    #[serde(default)]
    why: String,
    severity: Severity,
    #[serde(default)]
    off: bool,
    check: Check,
    #[serde(default)]
    except: BTreeMap<String, Except>,
    #[serde(default)]
    order: Option<f64>,
}

/// Only what's given changes. A new `check` takes the place of the whole one before. An exception that's null is taken away.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct RuleFields {
    name: Option<String>,
    why: Option<String>,
    severity: Option<Severity>,
    off: Option<bool>,
    check: Option<Check>,
    except: Option<BTreeMap<String, Option<Except>>>,
    order: Option<f64>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(rename = "LandscapeRepository")]
struct ListedRepository {
    id: Id,
    #[serde(flatten)]
    repository: Repository,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RepositoryFields {
    name: String,
    /// Where it is on the web.
    #[serde(default)]
    url: String,
    #[serde(default)]
    branch: String,
}

/// Which of what breaks a rule.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct WhichBreach {
    /// Only what breaks this rule, by its id.
    rule: Option<Id>,
    /// Only what's at least as severe.
    severity: Option<Severity>,
    /// Only what's about something in this domain.
    domain: Option<Id>,
    /// `true` has those too that are left as they are, with the reasons.
    left: Option<bool>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(rename = "RuleObject")]
struct Part {
    id: Id,
    name: String,
}

/// Something that isn't as a rule wants it. It's worked out from the model by fixed rules, so asking again gives the same.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Breach {
    /// Stays the same for as long as it's about the same.
    key: String,
    rule: Id,
    /// What the rule is called.
    name: String,
    severity: Severity,
    /// In one line.
    title: String,
    /// Why the rule is there.
    #[serde(skip_serializing_if = "String::is_empty")]
    why: String,
    objects: Vec<Part>,
    connections: Vec<Id>,
    /// Why it's left as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    left: Option<Except>,
}

/// How a rule came out.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct RuleState {
    rule: Id,
    name: String,
    /// `kept`, `broken`, `off`, `unclear`, or `no-code` for a rule about files, which a server has none of.
    state: String,
    /// How often it's broken, without what's left as it is.
    broken: usize,
    /// Why it can't be told.
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<String>,
}

/// What was looked at, and how each rule came out.
#[derive(Serialize, JsonSchema)]
struct RulesSummary {
    objects: usize,
    connections: usize,
    rules: Vec<RuleState>,
}

/// What the organization of a landscape decided about technologies, by their names.
fn decided(c: &Call, landscape: &str) -> Result<Verdicts> {
    let db = c.s.store.db();
    let q = "SELECT t.name, t.verdict FROM technologies t JOIN landscapes l ON l.organization = t.organization WHERE l.id = ? AND t.verdict IS NOT NULL";
    let mut q = db.prepare_cached(q)?;
    let all = q.query_map([landscape], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(all.into_iter().filter_map(|(n, v)| Some((plain_name(&n), serde_json::from_str::<Verdict>(&v).ok()?))).collect())
}

fn fields(v: Value) -> serde_json::Map<String, Value> {
    if let Value::Object(m) = v { m } else { Default::default() }
}

fn patch(m: &Model, v: Value) -> Command {
    Command::Patch { kind: Kind::Landscape, id: m.landscape.id.clone(), fields: fields(v) }
}

fn fine(m: &Model, r: &Rule) -> Result<()> {
    if r.name.trim().is_empty() || r.name.len() > 300 {
        return Err(Error::Bad("A rule has a name of up to 300 letters.".into()));
    }
    if r.what().is_none() {
        return Err(Error::Bad("This isn't a check that this server knows, or something in it isn't right. See RuleCheck in the description.".into()));
    }
    match r.trouble(m) {
        Some(t) => Err(Error::Bad(format!("This rule can't be told, as {}.", t.plain()))),
        None => Ok(()),
    }
}

fn given(c: &Call, landscape: &str, id: &str, made: bool) -> Result<Answer> {
    let (r, seq) = c.model(landscape, |m| m.landscape.rules.get(id).cloned().ok_or(Error::NotFound))?;
    let l = Listed { id: id.into(), rule: r };
    Ok(if made { Answer::made(l)? } else { Answer::json(l)? }.of_revision(seq))
}

/// What has to be merged into a rule to have it be another one.
fn between(old: &Rule, new: &Rule) -> Result<Value> {
    Ok(excalidraw_rs::architecture::merge_patch(&serde_json::to_value(old)?, &serde_json::to_value(new)?))
}

pub fn operations() -> Vec<Operation> {
    let id_of = |c: &Call, i: &Option<Id>| match i {
        Some(i) => crate::error::checked(i).map_err(|_| Error::Bad("An id has up to 64 letters, digits, - and _.".into())),
        None => Ok(c.new_id()),
    };
    vec![
        op(Method::GET, "/landscapes/{landscape}/rules", "rules.list", "Lists the rules of a landscape in their order").lists::<Listed>().at().does(|c| {
            let (all, seq) = c.model(&c.id("landscape")?, |m| Ok(in_order(m).into_iter().enumerate().map(|(i, (id, r))| (format!("{i:06}"), Listed { id: id.clone(), rule: r.clone() })).collect::<Vec<_>>()))?;
            Ok(c.page(all)?.of_revision(seq))
        }),
        op(Method::POST, "/landscapes/{landscape}/rules", "rules.create", "Adds a rule").body::<NewRule>().gives::<Listed>().at().does(move |c| {
            let (l, n): (_, NewRule) = (c.id("landscape")?, c.body()?);
            let id = id_of(c, &n.id)?;
            c.change(&l, &format!("Add the rule {}", n.name), |m| {
                if m.landscape.rules.contains_key(&id) {
                    return Err(Error::Conflict(format!("There's a rule with the id {id} already.")));
                }
                if m.landscape.rules.len() >= excalidraw_rs::architecture::rules::MOST_RULES {
                    return Err(Error::Conflict("There are too many rules already.".into()));
                }
                let order = n.order.unwrap_or_else(|| m.landscape.rules.values().map(|r| r.order + 1.0).fold(0.0, f64::max));
                let r = Rule { name: n.name.clone(), why: n.why.clone(), severity: n.severity, off: n.off, check: n.check.clone(), except: n.except.clone(), order, ..Default::default() };
                fine(m, &r)?;
                Ok(vec![patch(m, json!({ "rules": { id.clone(): serde_json::to_value(&r)? } }))])
            })?;
            given(c, &l, &id, true)
        }),
        op(Method::GET, "/landscapes/{landscape}/rules/{rule}", "rules.get", "Gives a rule").gives::<Listed>().at().does(|c| given(c, &c.id("landscape")?, &c.id("rule")?, false)),
        op(Method::PATCH, "/landscapes/{landscape}/rules/{rule}", "rules.update", "Changes some fields of a rule").body::<RuleFields>().gives::<Listed>().at().does(|c| {
            let (l, id, f) = (c.id("landscape")?, c.id("rule")?, c.fields::<RuleFields>()?);
            c.change(&l, "Change a rule", |m| {
                let old = m.landscape.rules.get(&id).ok_or(Error::NotFound)?;
                let mut v = serde_json::to_value(old)?;
                if let Some(o) = v.as_object_mut() {
                    for (k, x) in f {
                        match (k.as_str(), x) {
                            (_, Value::Null) => drop(o.remove(&k)),
                            // these come and go one by one
                            ("except", Value::Object(x)) => {
                                let all = o.entry("except").or_insert_with(|| json!({}));
                                for (k, x) in x {
                                    if let Some(all) = all.as_object_mut() {
                                        if x.is_null() { all.remove(&k); } else { all.insert(k, x); }
                                    }
                                }
                            }
                            (_, x) => drop(o.insert(k, x)),
                        }
                    }
                }
                let new: Rule = serde_json::from_value(v).map_err(|e| Error::Bad(format!("That can't be a rule: {e}.")))?;
                fine(m, &new)?;
                Ok(vec![patch(m, json!({ "rules": { id.clone(): between(old, &new)? } }))])
            })?;
            given(c, &l, &id, false)
        }),
        op(Method::DELETE, "/landscapes/{landscape}/rules/{rule}", "rules.delete", "Deletes a rule").at().does(|c| {
            let (l, id) = (c.id("landscape")?, c.id("rule")?);
            c.change(&l, "Delete a rule", |m| {
                m.landscape.rules.get(&id).ok_or(Error::NotFound)?;
                Ok(vec![patch(m, json!({ "rules": { id.clone(): null } }))])
            })?;
            Ok(Answer::Nothing)
        }),
        op(Method::GET, "/landscapes/{landscape}/breaches", "breaches.list", "Lists what isn't as the rules about the model want it, the most severe first. Those about code need the code: see excalipanel-cli")
            .query::<WhichBreach>().lists::<Breach>().at().does(|c| {
                let (l, w): (_, WhichBreach) = (c.id("landscape")?, c.query()?);
                let shared = decided(c, &l)?;
                let (all, seq) = c.model(&l, |m| {
                    if w.domain.as_ref().is_some_and(|d| !m.domains.contains_key(d)) || w.rule.as_ref().is_some_and(|r| !m.landscape.rules.contains_key(r)) {
                        return Err(Error::NotFound);
                    }
                    let o = check_model(m, &Graph::new(m), &shared);
                    let here = |b: &excalidraw_rs::architecture::rules::Breach| w.domain.as_ref().is_none_or(|d| b.objects.iter().any(|o| m.objects.get(o).is_some_and(|o| o.domain == *d)));
                    let some = o.breaches.into_iter().enumerate().filter(|(_, b)| w.rule.as_ref().is_none_or(|r| b.rule == *r) && w.severity.is_none_or(|s| b.severity <= s) && (b.except.is_none() || w.left == Some(true)) && here(b));
                    Ok(some.map(|(i, b)| {
                        let r = m.landscape.rules.get(&b.rule);
                        // the place it has stays about the same if something is found between two pages
                        let place = format!("{} {i:06} {}", b.severity as usize, b.key);
                        (place, Breach {
                            name: r.map(|r| r.name.clone()).unwrap_or_default(), why: r.map(|r| r.why.clone()).unwrap_or_default(), title: b.text.plain(), severity: b.severity, rule: b.rule, key: b.key,
                            objects: b.objects.iter().map(|o| Part { id: o.clone(), name: m.name_of(Kind::Object, o) }).collect(), connections: b.connections, left: b.except,
                        })
                    }).collect::<Vec<_>>())
                })?;
                Ok(c.page(all)?.of_revision(seq))
            }),
        op(Method::GET, "/landscapes/{landscape}/breaches/summary", "breaches.summary", "Says how each rule came out, and what was looked at").gives::<RulesSummary>().at().does(|c| {
            let l = c.id("landscape")?;
            let shared = decided(c, &l)?;
            let (v, seq) = c.model(&l, |m| {
                let o = check_model(m, &Graph::new(m), &shared);
                let rules = in_order(m).into_iter().map(|(id, r)| {
                    let s = o.states.get(id).cloned().unwrap_or(State::NoCode);
                    let broken = if let State::Broken(n) = &s { *n } else { 0 };
                    let problem = if let State::Unclear(t) = &s { Some(t.plain()) } else { None };
                    RuleState { rule: id.clone(), name: r.name.clone(), state: state_word(&s).0.into(), broken, problem }
                }).collect();
                Ok(RulesSummary { objects: o.objects, connections: o.connections, rules })
            })?;
            Ok(Answer::json(v)?.of_revision(seq))
        }),
        op(Method::GET, "/landscapes/{landscape}/repositories", "repositories.list", "Lists the repositories that things in a landscape are in, by name").lists::<ListedRepository>().at().does(|c| {
            let (all, seq) = c.model(&c.id("landscape")?, |m| Ok(m.landscape.code.repositories.iter().map(|(id, r)| (format!("{} {id}", plain_name(&r.name)), ListedRepository { id: id.clone(), repository: r.clone() })).collect::<Vec<_>>()))?;
            Ok(c.page(all)?.of_revision(seq))
        }),
        op(Method::PUT, "/landscapes/{landscape}/repositories/{repository}", "repositories.put", "Adds a repository, or changes the one with this id").body::<RepositoryFields>().gives::<ListedRepository>().at().does(|c| {
            let (l, id, f): (_, _, RepositoryFields) = (c.id("landscape")?, c.id("repository")?, c.body()?);
            if f.name.trim().is_empty() || !f.url.is_empty() && repository_address(&f.url).is_none() {
                return Err(Error::Bad("A repository has a name, and if it says where it is that's an address such as https://github.com/example/shop.".into()));
            }
            c.change(&l, &format!("Set the repository {}", f.name), |m| {
                if m.landscape.code.repositories.iter().any(|(i, r)| *i != id && plain_name(&r.name) == plain_name(&f.name)) {
                    return Err(Error::Conflict(format!("Another repository is called “{}”.", f.name)));
                }
                let some = |s: &str| if s.is_empty() { Value::Null } else { json!(s) };
                Ok(vec![patch(m, json!({ "code": { "repositories": { id.clone(): { "name": f.name.trim(), "url": some(&f.url), "branch": some(&f.branch) } } } }))])
            })?;
            let (r, seq) = c.model(&l, |m| m.landscape.code.repositories.get(&id).cloned().ok_or(Error::NotFound))?;
            Ok(Answer::json(ListedRepository { id, repository: r })?.of_revision(seq))
        }),
        op(Method::DELETE, "/landscapes/{landscape}/repositories/{repository}", "repositories.delete", "Deletes a repository, and takes it off all that says it's in there").at().does(|c| {
            let (l, id) = (c.id("landscape")?, c.id("repository")?);
            c.change(&l, "Delete a repository", |m| {
                m.landscape.code.repositories.get(&id).ok_or(Error::NotFound)?;
                Ok(excalidraw_rs::architecture::code::without_repository(m, &id))
            })?;
            Ok(Answer::Nothing)
        }),
    ]
}
