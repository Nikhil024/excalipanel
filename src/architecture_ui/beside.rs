//! What a server keeps beside a shared landscape: releases, how it stands with proposals, what somebody follows, and digests. It's asked for once it's
//! needed, and what others do with it comes by itself. An older server has none of it, and then none of it is offered.

use super::App;
use super::sharing::Link;
use crate::architecture::Id;
use crate::architecture::delivery::Release;
use crate::architecture::memory::Memory;
use crate::architecture::work::Work;
use crate::architecture::review::{Rules, Standing};
use crate::lang::visual;
use crate::shared::{Trouble, asking};
use egui::Context;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;
use web_time::Instant;

pub(super) type Coming = Receiver<Result<Value, Trouble>>;

/// What can be asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    Proposals,
    Releases,
    Follows,
    Digests,
    Mails,
    ReleaseHooks,
    Memories,
    Work,
    Runs,
    Dashboards,
}

const ALL: [What; 10] = [What::Proposals, What::Follows, What::Releases, What::Runs, What::Dashboards, What::Work, What::Memories, What::Digests, What::Mails, What::ReleaseHooks];

/// What's done with an answer besides asking again for what it changed.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Then {
    /// It's asked for anew.
    Again(What),
    /// The dialog that waits for it takes it.
    Dialog,
    /// What was kept of a dashboard is for the page that has it.
    Board,
    /// Something that was said about this proposal is on its way no more.
    Said(Id),
    Nothing,
}

#[derive(Default)]
pub struct Beside {
    /// Whether the server has any of this. Nothing before it answered.
    pub(super) there: Option<bool>,
    pub rules: Rules,
    pub standings: BTreeMap<Id, Standing>,
    /// The last ones, and whether there are more on the server.
    pub(super) releases: Option<Arc<Vec<Release>>>,
    pub(super) more_releases: bool,
    /// By what it is and its id: whether it's followed, or not to be heard of.
    pub(super) follows: BTreeMap<(String, Id), bool>,
    pub(super) digests: Option<Value>,
    /// Which mails whoever is signed in wants, with all else they prefer.
    pub(super) preferences: Option<Value>,
    pub(super) hooks: Option<Vec<Value>>,
    pub(crate) memories: Option<Arc<Vec<Memory>>>,
    pub(crate) work: Option<Arc<Vec<Work>>>,
    /// An older server has none of these, which is known once it was asked.
    pub(super) no_memories: bool,
    /// What was found running, and the clusters that the server asks if whoever is here may know of them.
    pub(super) looks: Option<Arc<Vec<crate::architecture::runs::Look>>>,
    pub(super) clusters: Option<Vec<Value>>,
    pub(super) dashboards: Option<Arc<super::dashboards::There>>,
    pub(super) board_answer: Option<Result<Value, String>>,
    wants: Vec<What>,
    asked: Option<(What, Coming)>,
    doing: Vec<(Coming, Then)>,
    /// What came for the dialog that's open.
    pub(super) answer: Option<Result<Value, String>>,
    /// What came of reviews that were sent, by their proposals. They have a place of their own, as somebody can be on another page by then.
    pub(super) said: Vec<(Id, Result<(), String>)>,
    /// Why an admin changes the landscape without a proposal just now.
    pub(super) around: Option<String>,
    /// Why it couldn't be asked for, until when that counts.
    again: Option<Instant>,
}

impl Beside {
    pub(super) fn want(&mut self, w: What) {
        if !self.wants.contains(&w) && self.asked.as_ref().is_none_or(|a| a.0 != w) {
            self.wants.push(w);
        }
    }

    /// Asks once more, also if it was asked for just now.
    pub(super) fn want_again(&mut self, w: What) {
        if !self.wants.contains(&w) {
            self.wants.push(w);
        }
    }

    pub(super) fn is_doing(&self) -> bool {
        !self.doing.is_empty()
    }

    /// Something that the server tells by itself. Gives whether it was for this.
    pub(super) fn hear(&mut self, name: &str, v: &Value) -> bool {
        match name {
            "release" => {
                let Some(all) = &mut self.releases else { return true };
                let all = Arc::make_mut(all);
                let id = v["id"].as_str().unwrap_or_default();
                let r: Option<Release> = serde_json::from_value(v.clone()).ok().filter(|_| v["gone"] != true);
                match (all.iter().position(|x| x.id == id), r) {
                    // what comes twice can come in another order
                    (Some(i), Some(r)) => if all[i].updated <= r.updated { all[i] = r },
                    (Some(i), None) => drop(all.remove(i)),
                    (None, Some(r)) => all.push(r),
                    (None, None) => {}
                }
            }
            "proposals" => self.want_again(What::Proposals),
            "memory" => {
                let Some(all) = &mut self.memories else { return true };
                let all = Arc::make_mut(all);
                let id = v["id"].as_str().unwrap_or_default();
                let r: Option<Memory> = serde_json::from_value(v.clone()).ok().filter(|_| v["gone"] != true);
                match (all.iter().position(|x| x.id == id), r) {
                    (Some(i), Some(r)) => if all[i].updated <= r.updated { all[i] = r },
                    (Some(i), None) => drop(all.remove(i)),
                    (None, Some(r)) => all.push(r),
                    (None, None) => {}
                }
            }
            // what somebody may see of one isn't the same for everybody, so it's asked for
            "work" => self.want_again(What::Work),
            "runs" => if self.looks.is_some() { self.want_again(What::Runs) },
            "dashboards" => if let Some(d) = &mut self.dashboards && !Arc::make_mut(d).hear(v) { self.want_again(What::Dashboards) },
            _ => return false,
        }
        true
    }

    fn take(&mut self, w: What, v: Value) {
        self.there = Some(true);
        match w {
            What::Proposals => {
                self.rules = serde_json::from_value(v["rules"].clone()).unwrap_or_default();
                let all: Vec<Standing> = serde_json::from_value(v["proposals"].clone()).unwrap_or_default();
                self.standings = all.into_iter().map(|s| (s.draft.clone(), s)).collect();
            }
            What::Releases => {
                self.releases = Some(Arc::new(serde_json::from_value(v["releases"].clone()).unwrap_or_default()));
                self.more_releases = v["more"] == true;
            }
            What::Follows => {
                let text = |f: &Value, k: &str| f[k].as_str().unwrap_or_default().to_string();
                self.follows = v.as_array().into_iter().flatten().map(|f| ((text(f, "what"), text(f, "item")), f["stopped"] != true)).collect();
            }
            What::Digests => self.digests = Some(v),
            What::Mails => self.preferences = Some(v["preferences"].clone()),
            What::ReleaseHooks => self.hooks = v.as_array().cloned(),
            What::Memories => self.memories = Some(Arc::new(serde_json::from_value(v["memories"].clone()).unwrap_or_default())),
            What::Work => self.work = Some(Arc::new(serde_json::from_value(v["sessions"].clone()).unwrap_or_default())),
            What::Runs => {
                let l: Vec<crate::architecture::runs::Look> = serde_json::from_value(v["looks"].clone()).unwrap_or_default();
                if self.looks.as_ref().is_none_or(|was| **was != l) {
                    self.looks = Some(Arc::new(l));
                }
                self.clusters = v["clusters"].as_array().cloned();
            }
            What::Dashboards => self.dashboards = Some(Arc::new(super::dashboards::There::read(&v))),
        }
    }
}

impl App {
    /// What the server has beside the landscape in front, if it's shared and the server has any of it.
    pub fn there(&self) -> Option<&Beside> {
        self.shared().map(|x| &x.beside).filter(|b| b.there == Some(true))
    }

    pub(super) fn beside_mut(&mut self) -> Option<&mut Beside> {
        self.shared_mut().map(|x| &mut x.beside).filter(|b| b.there == Some(true))
    }

    /// Whether how the landscape in front is now can only be changed by a proposal.
    pub fn only_proposals(&self) -> bool {
        self.session().and_then(|s| s.mirror()).is_some_and(|m| m.closed)
    }

    pub(super) fn look_after_beside(&mut self, ctx: &Context) {
        let Some(x) = self.shared_mut() else { return };
        let online = x.link == Link::Online;
        let (a, l, o) = (x.account.clone(), x.landscape.clone(), x.info.organization.clone());
        let b = &mut x.beside;
        let mut said = vec![];
        let mut left = vec![];
        for (r, then) in std::mem::take(&mut b.doing) {
            match (r.try_recv(), then) {
                (Err(TryRecvError::Empty), then) => left.push((r, then)),
                (Ok(Ok(_)), Then::Again(w)) => b.want_again(w),
                (Ok(Ok(v)), Then::Dialog) => b.answer = Some(Ok(v)),
                (Ok(r), Then::Board) => b.board_answer = Some(r.map_err(|e| e.to_string())),
                (Ok(Err(e)), Then::Dialog) => b.answer = Some(Err(e.to_string())),
                (Ok(Ok(_)), Then::Said(d)) => {
                    b.said.push((d, Ok(())));
                    b.want_again(What::Proposals);
                }
                (Ok(Err(e)), Then::Said(d)) => b.said.push((d, Err(e.to_string()))),
                (Ok(Err(e)), then) => {
                    said.push(e.to_string());
                    // so that what was shown already is as it's there
                    if let Then::Again(w) = then {
                        b.want_again(w);
                    }
                }
                _ => {}
            }
        }
        b.doing.extend(left);
        if let Some((w, r)) = b.asked.take() {
            match r.try_recv() {
                Ok(Ok(v)) => b.take(w, v),
                Ok(Err(Trouble::NotThere | Trouble::No(..))) if w == What::Proposals && b.there.is_none() => {
                    b.there = Some(false);
                    b.wants.clear();
                }
                Ok(Err(Trouble::NotThere | Trouble::No(404 | 405, ..))) if matches!(w, What::Memories | What::Work) => {
                    b.no_memories = true;
                    b.wants.retain(|w| !matches!(w, What::Memories | What::Work));
                }
                Ok(Err(_)) => {
                    b.again = Some(Instant::now() + Duration::from_secs(20));
                    b.want(w);
                }
                Err(TryRecvError::Empty) => b.asked = Some((w, r)),
                Err(_) => {}
            }
        }
        if !online {
            // what was missed meanwhile isn't told later
            if b.there == Some(true) && !b.wants.contains(&What::Proposals) {
                b.want(What::Proposals);
                b.want(What::Follows);
                if b.releases.is_some() {
                    b.want(What::Releases);
                }
                if b.memories.is_some() {
                    b.want(What::Memories);
                }
                if b.work.is_some() {
                    b.want(What::Work);
                }
                if b.looks.is_some() {
                    b.want(What::Runs);
                }
                if b.dashboards.is_some() {
                    b.want(What::Dashboards);
                }
            }
        } else if b.there != Some(false) && b.asked.is_none() && b.again.is_none_or(|t| t < Instant::now()) {
            if b.there.is_none() {
                b.want(What::Proposals);
                b.want(What::Follows);
            } else if b.work.is_none() && !b.no_memories {
                // who works on what is marked on diagrams
                b.want(What::Work);
            }
            if let Some(i) = ALL.iter().find_map(|w| b.wants.iter().position(|x| x == w)) {
                let w = b.wants.remove(i);
                let path = match w {
                    What::Proposals => format!("/landscapes/{l}/proposals"),
                    What::Releases => format!("/landscapes/{l}/releases"),
                    What::Follows => format!("/landscapes/{l}/follows"),
                    What::ReleaseHooks => format!("/landscapes/{l}/release-hooks"),
                    What::Runs => format!("/landscapes/{l}/runs"),
                    What::Dashboards => format!("/landscapes/{l}/dashboards"),
                    What::Digests => format!("/organizations/{o}/digests"),
                    What::Mails => "/me".into(),
                    What::Memories => format!("/landscapes/{l}/memories"),
                    What::Work => format!("/landscapes/{l}/work"),
                };
                b.asked = Some((w, asking(ctx, move || async move { a.ask("GET", &path, None).await })));
            }
        }
        let closed = b.there == Some(true) && b.rules.only_proposals && b.around.is_none();
        if let Some(m) = self.session_mut().and_then(|s| s.mirror_mut())
            && m.closed != closed
        {
            m.closed = closed;
        }
        for s in said {
            self.tell(visual(&s));
        }
        // also if somebody turned to another page meanwhile
        self.send_dashboards(ctx);
    }

    /// Asks the server to do something beside the landscape in front. `path` begins after its address.
    pub(super) fn do_beside(&mut self, ctx: &Context, method: &'static str, path: &str, body: Value, then: Then) {
        let Some(x) = self.shared() else { return };
        let path = format!("/landscapes/{}{path}", x.landscape);
        self.do_there(ctx, method, path, body, then);
    }

    /// The same anywhere on the server.
    pub(super) fn do_there(&mut self, ctx: &Context, method: &'static str, path: String, body: Value, then: Then) {
        let Some(x) = self.shared_mut() else { return };
        let a = x.account.clone();
        if x.link != Link::Online {
            let why = crate::lang::t("arch.needs_connection", "That needs a connection to the server").to_string();
            match then {
                Then::Said(d) => return x.beside.said.push((d, Err(why))),
                Then::Board => return x.beside.board_answer = Some(Err(why)),
                _ => x.beside.answer = Some(Err(why)),
            }
            if then != Then::Dialog {
                self.tell(crate::lang::t("arch.needs_connection", "That needs a connection to the server"));
            }
            return;
        }
        // what came for a dialog stays until another one asks, whatever else is done meanwhile
        if then == Then::Dialog {
            x.beside.answer = None;
        }
        x.beside.doing.push((asking(ctx, move || async move { a.ask(method, &path, (method != "DELETE").then_some(&body)).await }), then));
    }

    /// What came of what a dialog asked for, once.
    pub(super) fn came_back(&mut self) -> Option<Result<Value, String>> {
        self.shared_mut()?.beside.answer.take()
    }

    pub(super) fn is_doing_beside(&self) -> bool {
        self.shared().is_some_and(|x| x.beside.is_doing())
    }

    /// Whether something is followed: by choice, not at all by choice, or neither.
    pub(super) fn followed(&self, what: &str, item: &str) -> Option<bool> {
        self.there()?.follows.get(&(what.to_string(), item.into())).copied()
    }

    /// Follows something, or doesn't want to hear of it. It's seen at once.
    pub(super) fn follow(&mut self, ctx: &Context, what: &str, item: &str, on: Option<bool>) {
        let Some(b) = self.beside_mut() else { return };
        let key = (what.to_string(), Id::from(item));
        match on {
            Some(on) => drop(b.follows.insert(key, on)),
            None => drop(b.follows.remove(&key)),
        }
        let how = match on {
            Some(true) => "following",
            Some(false) => "stopped",
            None => "usual",
        };
        let path = if what == "landscape" { "/follows".to_string() } else { format!("/follows/{what}/{item}") };
        self.do_beside(ctx, "PUT", &path, json!({ "how": how }), Then::Again(What::Follows));
    }
}
