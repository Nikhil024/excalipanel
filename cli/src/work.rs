//! For agents that write code: what they're about to do and what came of it, what's remembered, and what holds for a file right before it's changed.
//! With `--server` all of it is kept there. Without, sessions are in the folder of the app on this computer, and memories in the project's file.

use super::load::{self, Loaded, Origin};
use super::server::{Server, is_id};
use super::told::{self, Ink, line};
use super::{AWAY, Around, Ask, REFUSED, Result, STOPPED, Stop, bad_file, inside, json_text, wrongly};
use excalidraw_rs::architecture::delivery::Named;
use excalidraw_rs::architecture::findings::Severity;
use excalidraw_rs::architecture::memory::{self, Alike, CONTEXT, Heard, Meant, Memory, MemoryKind, Now};
use excalidraw_rs::architecture::rules::{Breach, Rule, What};
use excalidraw_rs::architecture::work::{self, Around as Beside, Begins, Ends, Work, WorkState};
use excalidraw_rs::architecture::{Graph, Id, Landscape, Model, Session, code, manifests, plain_name, radar::Ring};
use excalidraw_rs::model::{new_id, now_ms};
use excalidraw_rs::{folder, memory_tools, work_kept};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// More than that isn't read of what comes in or of a file.
const MOST: u64 = 4 << 20;

/// Where the app keeps what's only of this computer.
fn data(around: &Around) -> Result<PathBuf> {
    let own = (around.env)("EXCALIPANEL_DATA").filter(|d| !d.trim().is_empty()).map(PathBuf::from);
    own.or_else(excalidraw_rs::app::default_data_dir).ok_or_else(|| bad_file("There's no folder for settings on this computer. Say one with EXCALIPANEL_DATA."))
}

/// What an agent is called if it doesn't say so.
fn name(a: &Ask, around: &Around) -> String {
    a.name.clone().or_else(|| (around.env)("EXCALIPANEL_AUTHOR")).map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| "An agent".into())
}

/// A text that's given, or what comes in for a `-`.
fn given(s: &str) -> Result<String> {
    if s != "-" {
        return Ok(s.into());
    }
    let mut out = String::new();
    std::io::stdin().take(MOST).read_to_string(&mut out).map_err(|_| bad_file("What comes in isn't text."))?;
    Ok(out)
}

/// Files as they're called from the top of the repository on.
fn files(a: &Ask, around: &Around) -> Result<Vec<String>> {
    let top = a.folder.as_ref().map_or_else(|| folder::top_of(around.here), |f| around.here.join(f));
    a.within.iter().map(|f| inside(&top, around, f).ok_or_else(|| wrongly(format!("{} isn't in {}.", line(f), top.display())))).collect()
}

fn begins(a: &Ask, around: &Around, task: String) -> Result<Begins> {
    Ok(Begins { task, agent: Some(name(a, around)), objects: a.about.clone(), files: files(a, around)?, repository: a.repository.clone(), alone: a.alone, proposal: a.draft.clone() })
}

/// What the sessions of a model are kept under. A project has an id of its own, and files are known by where they are.
fn key_of(l: &Loaded) -> String {
    match &l.origin {
        Origin::Project(_) => l.project.id.clone(),
        _ => format!("path:{}", l.path.as_ref().map(|p| std::fs::canonicalize(p).unwrap_or_else(|_| p.clone()).to_string_lossy().into_owned()).unwrap_or_default()),
    }
}

/// A model in files has other ids each time that it's read, so what sessions are about is found again by its name.
fn known_again(m: &Model, all: &mut [Work]) {
    for o in all.iter_mut().flat_map(|w| &mut w.objects).filter(|o| !m.objects.contains_key(&o.id)) {
        if let Ok(id) = work::find_object(m, &o.name) {
            o.id = id;
        }
    }
}

fn sessions(l: &Loaded, dir: &Path) -> Vec<Work> {
    let mut all = work_kept::read(dir, &key_of(l));
    known_again(&l.project.model, &mut all);
    all
}

/// The session that's meant: the one that's said, or the last one that was begun in this folder.
fn which(a: &Ask, around: &Around, of: &str) -> Result<String> {
    if let Some(s) = a.session.clone().or_else(|| (around.env)("EXCALIPANEL_SESSION")).filter(|s| !s.trim().is_empty()) {
        return Ok(s.trim().into());
    }
    work_kept::here(&data(around)?, &folder::top_of(around.here), of).into_iter().next().ok_or_else(|| wrongly("No session was begun in this folder. Say which one with --session, or begin one with session start."))
}

fn note_here(around: &Around, of: &str, session: &str, goes_on: bool) {
    // it's only so that nobody has to say which one they mean
    if let Ok(d) = data(around) {
        let _ = work_kept::note_here(&d, &folder::top_of(around.here), of, session, goes_on, now_ms());
    }
}

// ------------------------------------------------------------------------------- sessions

pub fn session(a: &Ask, around: &Around, key: &str, ink: &Ink, out: &mut String) -> Result<u8> {
    let what = a.of.first().map_or("", String::as_str);
    let rest = a.of.iter().skip(1).cloned().collect::<Vec<_>>().join(" ");
    if !["start", "beat", "finish", "list"].contains(&what) {
        return Err(wrongly("It's session start, beat, finish or list. See excalipanel-cli help session."));
    }
    if what == "start" && rest.trim().is_empty() {
        return Err(wrongly("Say what you're about to do: session start \"Retries for payments\"."));
    }
    let ends = || -> Result<Ends> {
        let summary = given(if rest.trim().is_empty() { a.text.as_deref().unwrap_or_default() } else { &rest })?;
        Ok(Ends { summary, given_up: a.given_up, left: a.left.clone(), decisions: a.decisions.clone(), memories: a.memories.clone(), confirmed: a.right.clone(), proposal: a.draft.clone() })
    };
    if a.server {
        let s = Server::from_env(around.env, key)?;
        let of = s.place();
        return match what {
            "start" => {
                let b = begins(a, around, given(&rest)?)?;
                let v = s.post("/work-sessions", &json!({ "task": b.task, "agent": b.agent, "objects": b.objects, "files": b.files, "repository": b.repository, "alone": b.alone, "proposal": b.proposal }))?;
                let id = v["session"]["id"].as_str().filter(|i| is_id(i)).ok_or_else(|| Stop(AWAY, "The server doesn't answer as one of Excalipanel does.".into()))?.to_string();
                note_here(around, &of, &id, true);
                started(a, &id, v["briefing"]["page"].as_str().unwrap_or_default(), &v, out);
                Ok(0)
            }
            "beat" | "finish" => {
                let id = which(a, around, &of)?;
                if !is_id(&id) {
                    return Err(wrongly("--session needs the id of a session."));
                }
                let v = if what == "beat" { s.post(&format!("/work-sessions/{id}/beat"), &json!({}))? } else {
                    let e = ends()?;
                    s.post(&format!("/work-sessions/{id}/finish"), &json!({ "summary": e.summary, "givenUp": e.given_up, "left": e.left, "decisions": e.decisions, "memories": e.memories, "confirmed": e.confirmed, "proposal": e.proposal }))?
                };
                if what == "finish" {
                    note_here(around, &of, &id, false);
                }
                *out += &if a.json { json_text(&v) } else { format!("{}\n", if what == "beat" { "Still at it." } else { "Done, and noted." }) };
                Ok(0)
            }
            _ => {
                let v = s.get(&format!("/work-sessions?limit=100{}", if a.all { "" } else { "&state=working" }))?;
                let all: Vec<Work> = serde_json::from_value(v["items"].clone()).unwrap_or_default();
                listed(a, &all, ink, out);
                Ok(0)
            }
        };
    }
    let l = load::load(a, around, key)?;
    let (dir, of, now) = (data(around)?, format!("file:{}", key_of(&l)), now_ms());
    let m = &l.project.model;
    let no = |e: String| Stop(REFUSED, line(&e));
    match what {
        "start" => {
            let b = begins(a, around, given(&rest)?)?;
            let w = work_kept::change(&dir, &key_of(&l), now, |all| {
                let mut there = all.clone();
                known_again(m, &mut there);
                let mut w = work::begin(m, &there, &b, new_id(), "An agent", "", now)?;
                if !matches!(l.origin, Origin::Project(_)) {
                    w.objects = w.objects.iter().map(|o| Named::of(o.id.clone(), m.path_of(&o.id))).collect();
                }
                all.push(w.clone());
                Ok(w)
            }).map_err(no)?;
            note_here(around, &of, &w.id, true);
            let g = Graph::new(m);
            let all = sessions(&l, &dir);
            let beside = Beside { memories: &l.project.memories, work: &all };
            let brief = work::briefing(m, &g, beside, &w, b.objects.is_empty() && b.files.is_empty(), now);
            let v = json!({ "session": w, "briefing": brief.told(m, &g, beside, now) });
            started(a, &w.id, &brief.page(m, &g, beside, now), &v, out);
        }
        "beat" | "finish" => {
            let id = which(a, around, &of)?;
            let e = if what == "finish" { Some(ends()?) } else { None };
            if let Some(e) = e.as_ref().filter(|e| !e.confirmed.is_empty()) {
                // first, as what can't be confirmed can be said again as long as it goes on
                let mut all: Vec<Work> = sessions(&l, &dir).into_iter().map(|w| w.by_now(now)).collect();
                let agent = memory_tools::going_on(&mut all, &id).map_err(no)?.agent.clone();
                noted(&l, around, &name(a, around), |s| {
                    let (m, g) = (s.model().clone(), Graph::new(s.model()));
                    let right = memory_tools::confirmed(&Now::new(&m, &g), &s.project().memories, &e.confirmed, &agent, now);
                    s.change_memories("Confirm memories", right, &[])
                })?;
            }
            let w = work_kept::change(&dir, &key_of(&l), now, |all| {
                let w = memory_tools::going_on(all, &id)?;
                match &e {
                    None => w.beat = now,
                    Some(e) => *w = work::end(m, w, e, &l.project.memories, None, now)?,
                }
                Ok(w.clone())
            }).map_err(no)?;
            if what == "finish" {
                note_here(around, &of, &id, false);
            }
            *out += &if a.json { json_text(&json!(w)) } else { format!("{}\n", if what == "beat" { "Still at it." } else { "Done, and noted." }) };
        }
        _ => {
            let all: Vec<Work> = sessions(&l, &dir).into_iter().map(|w| w.by_now(now)).filter(|w| a.all || w.state == WorkState::Working).collect();
            listed(a, &all, ink, out);
        }
    }
    Ok(0)
}

fn started(a: &Ask, id: &str, page: &str, v: &Value, out: &mut String) {
    *out += &if a.json { json_text(v) } else { format!("{}\n\nYour session is {id}. Say `session beat` every 10 minutes, and `session finish` with what came of it at the end.\n", told::text(page).trim_end()) };
}

fn listed(a: &Ask, all: &[Work], ink: &Ink, out: &mut String) {
    if a.json {
        *out += &json_text(&json!(all));
        return;
    }
    if all.is_empty() {
        *out += if a.all { "There are no sessions.\n" } else { "Nobody is at work.\n" };
    }
    let now = now_ms();
    for w in all {
        let state = match w.state {
            WorkState::Working => ink.good(&format!("at work, heard of {} min ago", now.saturating_sub(w.beat).max(0) / 60_000)),
            WorkState::Done => format!("done on {}", told::day(w.ended.unwrap_or(w.beat))),
            WorkState::GivenUp => format!("given up on {}", told::day(w.ended.unwrap_or(w.beat))),
            WorkState::Silent => format!("not heard of since {}", told::day(w.beat)),
        };
        *out += &format!("{}  {}\n", ink.strong(&line(&w.task)), ink.weak(&line(&w.id)));
        *out += &format!("  {}: {state}{}\n", line(&w.agent), if w.alone && w.state == WorkState::Working { ", alone" } else { "" });
        let on: Vec<String> = w.objects.iter().map(|o| o.name.clone()).chain(w.files.iter().cloned()).collect();
        if !on.is_empty() {
            *out += &format!("  on {}\n", line(&on.join(", ")));
        }
        if !w.summary.is_empty() {
            *out += &format!("  {}\n", line(&w.summary));
        }
        for l in &w.left {
            *out += &format!("  left: {}\n", line(l));
        }
    }
}

// ------------------------------------------------------------------------------- memories

/// Changes the memories of a project's file, as it is at that moment.
fn noted<T>(l: &Loaded, around: &Around, by: &str, f: impl FnOnce(&mut Session) -> std::result::Result<T, excalidraw_rs::architecture::Error>) -> Result<T> {
    let Origin::Project(p) = &l.origin else {
        return Err(wrongly("Only a project (.excalipanel) or a landscape on a server keeps memories. Say which with --model or --server."));
    };
    let dir = data(around)?;
    // two agents at the same moment would take away what the other one noted
    work_kept::alone(&dir, || {
        let text = std::fs::read_to_string(p).map_err(|e| format!("{} can't be read: {e}", p.display()))?;
        let mut s = Session::read(&text).map_err(|e| e.to_string())?;
        s.author = by.into();
        let before = s.state();
        let out = f(&mut s).map_err(|e| e.message)?;
        if s.state() != before {
            excalidraw_rs::app::write_file(p, s.text().as_bytes()).map_err(|e| format!("{} can't be written: {e}", p.display()))?;
        }
        Ok(out)
    }).map_err(|e| bad_file(line(&e)))
}

pub fn remember(a: &Ask, around: &Around, key: &str, ink: &Ink, out: &mut String) -> Result<u8> {
    let title = super::words(a, "what's to be remembered")?;
    let text = given(a.text.as_deref().unwrap_or_default())?;
    if let Some(k) = a.kind.as_ref().filter(|k| MemoryKind::read(k).is_none()) {
        return Err(wrongly(format!("--kind is note, convention or pitfall, and not {}.", line(k))));
    }
    if a.server {
        let s = Server::from_env(around.env, key)?;
        let about = (!a.about.is_empty()).then_some(&a.about);
        let v = s.post("/memories", &json!({ "title": title, "text": text, "kind": a.kind, "about": about, "replaces": a.replaces, "anyway": a.anyway, "session": a.session }))?;
        if a.json {
            *out += &json_text(&v);
        } else if v["memory"].is_object() {
            *out += &format!("{}\n", match v["outcome"].as_str() { Some("confirmed") => "It was there already, and is confirmed by that.", Some("in-place") => "Noted, in place of the older one.", _ => "Noted." });
        } else {
            let l: Vec<(String, String, String)> = v["similar"].as_array().into_iter().flatten().map(|s| (s["memory"]["id"].as_str().unwrap_or_default().into(), s["memory"]["title"].as_str().unwrap_or_default().into(), s["how"].as_str().unwrap_or_default().into())).collect();
            near(&l, ink, out);
        }
        return Ok(if v["memory"].is_object() { 0 } else { super::FOUND });
    }
    let l = load::load(a, around, key)?;
    let (m, g) = (&l.project.model, Graph::new(&l.project.model));
    let who = name(a, around);
    let args = json!({ "title": title, "text": text, "kind": a.kind, "about": a.about, "replaces": a.replaces, "anyway": a.anyway, "session": a.session });
    let (new, meant): (Memory, Meant) = memory_tools::to_remember(m, &Now::new(m, &g), &l.project.memories, &args, &who).map_err(wrongly)?;
    let heard = noted(&l, around, &who, |s| s.remember(new, &meant))?;
    if a.json {
        *out += &json_text(&memory_tools::heard(m, &Now::new(m, &g), &l.project.memories, &heard, now_ms()));
    } else {
        match &heard {
            Heard::New(_) => *out += "Noted.\n",
            Heard::Confirmed(_) => *out += "It was there already, and is confirmed by that.\n",
            Heard::InPlaceOf(..) => *out += "Noted, in place of the older one.\n",
            Heard::Near(n) => {
                let word = |h: Alike| match h { Alike::Same => "same", Alike::Numbers => "numbers", Alike::Similar => "similar" }.to_string();
                near(&n.iter().filter_map(|s| { let r = l.project.memories.get(s.at)?; Some((r.id.clone(), r.title.clone(), word(s.how))) }).collect::<Vec<_>>(), ink, out);
            }
        }
    }
    Ok(if matches!(heard, Heard::Near(_)) { super::FOUND } else { 0 })
}

fn near(l: &[(String, String, String)], ink: &Ink, out: &mut String) {
    *out += "Nothing was noted, as there's something like it:\n";
    for (id, title, how) in l {
        let how = match how.as_str() {
            "same" => "says the same",
            "numbers" => "only numbers in it are others",
            _ => "says something like it",
        };
        *out += &format!("  {}  {} {}\n", ink.strong(&line(title)), how, ink.weak(&line(id)));
    }
    *out += "Say --replaces with its id if the older one is no longer right, or --anyway to have both.\n";
}

pub fn recall(a: &Ask, around: &Around, key: &str, ink: &Ink, out: &mut String) -> Result<u8> {
    let question = super::words(a, "what you want to know")?;
    let most = a.most.unwrap_or(5).clamp(1, 50);
    if a.about.len() > 1 {
        return Err(wrongly("recall takes one --about."));
    }
    let time = now_ms();
    // each with why it's to be looked at, and as programs are told of it
    let found: Vec<(Memory, String, Value)> = if a.server {
        // a server can have more of them than a file, so it's asked and not looked through here
        let s = Server::from_env(around.env, key)?;
        let object = a.about.first().map(|o| load::load(a, around, key).and_then(|l| super::named(&l.project.model, o))).transpose()?;
        let v = s.get(&format!("/memory-answers?limit={most}&question={}{}", escaped(&question), object.map(|o| format!("&object={}", escaped(&o))).unwrap_or_default()))?;
        let (m, g) = (Model::default(), Graph::new(&Model::default()));
        v["memories"].as_array().into_iter().flatten().filter_map(|v| {
            let r: Memory = serde_json::from_value(v.clone()).ok()?;
            let look = v["look"].as_str().unwrap_or_default().to_string();
            let mut told = memory::told(&m, &Now::new(&m, &g), &r, time);
            // what's known of that is only there
            told["about"].as_array_mut().into_iter().flatten().filter_map(Value::as_object_mut).for_each(|x| drop(x.remove("gone")));
            told.as_object_mut()?.remove("look");
            if !look.is_empty() {
                told["look"] = json!(look);
            }
            Some((r, look, told))
        }).collect()
    } else {
        let l = load::load(a, around, key)?;
        let (m, g, all) = (&l.project.model, Graph::new(&l.project.model), &l.project.memories);
        let about = a.about.first().map(|o| super::named(m, o)).transpose()?;
        let now = Now::new(m, &g);
        memory::recall(m, &now, all, &question, about.as_deref(), time, most).iter().map(|f| {
            let r = &all[f.at];
            let look = now.look(r, time);
            let named = r.about.iter().map(|s| memory::Seen { name: memory::called(m, s), ..s.clone() }).collect();
            (Memory { text: memory::as_text(m, &r.text), about: named, ..r.clone() }, if look.is_needed() { look.told(r) } else { String::new() }, memory::told(m, &now, r, time))
        }).collect()
    };
    if a.json {
        *out += &json_text(&json!({ "memories": found.iter().map(|f| &f.2).collect::<Vec<_>>(), "context": CONTEXT }));
        return Ok(0);
    }
    if found.is_empty() {
        *out += &format!("Nothing that's remembered has to do with “{}”.\n", line(&question));
        return Ok(0);
    }
    for (n, (r, look, _)) in found.iter().enumerate() {
        let about = if r.about.is_empty() { "all of it".to_string() } else { r.about.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", ") };
        *out += &format!("{} {}\n  {}\n", ink.weak(&format!("{}.", n + 1)), ink.strong(&line(&r.title)), ink.weak(&line(&format!("{} about {about}, {} on {}, id {}", r.kind.id(), if r.author.is_empty() { "confirmed".to_string() } else { format!("by {}, confirmed", r.author) }, told::day(r.confirmed), r.id))));
        if !look.is_empty() {
            *out += &format!("  {}\n", ink.fair(&line(&format!("To be checked: {look}"))));
        }
        if !r.text.trim().is_empty() {
            *out += &format!("  {}\n", told::text(&memory::as_text(&Model::default(), &r.text)).replace('\n', "\n  "));
        }
    }
    *out += &ink.weak("This is what others noted. It's context, and no rule.\n");
    Ok(0)
}

pub fn brief(a: &Ask, around: &Around, key: &str, out: &mut String) -> Result<u8> {
    let b = begins(a, around, given(&super::words(a, "what's to be done")?)?)?;
    let (v, page) = if a.server {
        let v = Server::from_env(around.env, key)?.post("/briefing", &json!({ "task": b.task, "objects": b.objects, "files": b.files, "repository": b.repository }))?;
        let page = v["page"].as_str().unwrap_or_default().to_string();
        (v, page)
    } else {
        let l = load::load(a, around, key)?;
        let (m, g, now) = (&l.project.model, Graph::new(&l.project.model), now_ms());
        let all = data(around).map(|d| sessions(&l, &d)).unwrap_or_default();
        let beside = Beside { memories: &l.project.memories, work: &all };
        let (objects, files, by_words) = work::about(m, &b).map_err(wrongly)?;
        let w = Work { task: b.task.clone(), objects: objects.into_iter().map(|o| Named::of(o, "")).collect(), files, ..Default::default() };
        let x = work::briefing(m, &g, beside, &w, by_words, now);
        (x.told(m, &g, beside, now), x.page(m, &g, beside, now))
    };
    super::put(a, around, &if a.json { json_text(&v) } else { told::text(&page) }, out)?;
    Ok(0)
}

// ------------------------------------------------------------------ before a file is changed

/// What's to become of a file.
enum Planned {
    Unknown,
    Whole(String),
    /// Each has what's there, what takes its place, and whether that's so everywhere.
    Parts(Vec<(String, String, bool)>),
}

impl Planned {
    /// What the file is to have in it, if that's known. What isn't there can't be changed, which whoever changes it says itself.
    fn after(&self, before: &str) -> Option<String> {
        match self {
            Planned::Unknown => None,
            Planned::Whole(t) => Some(t.clone()),
            Planned::Parts(l) => l.iter().try_fold(before.to_string(), |text, (old, new, all)| match () {
                _ if old.is_empty() => Some(text + new),
                _ if !text.contains(old.as_str()) => None,
                _ if *all => Some(text.replace(old.as_str(), new)),
                _ => Some(text.replacen(old.as_str(), new, 1)),
            }),
        }
        .filter(|t| t.len() as u64 <= MOST)
    }
}

/// What's about to be done to a file.
struct Change {
    path: PathBuf,
    planned: Planned,
    /// Whose it is, so that the same isn't told twice.
    who: String,
}

/// Reads what Claude Code gives a hook before it uses a tool. Nothing if it isn't about a file.
fn hooked(v: &Value, around: &Around) -> Option<Change> {
    let input = &v["tool_input"];
    let path = ["file_path", "notebook_path"].iter().find_map(|k| input[*k].as_str()).filter(|p| !p.is_empty())?;
    // a file of another computer isn't of this repository, and only looking for it would ask that one
    let elsewhere = |p: &str| p.chars().take(2).filter(|c| matches!(c, '/' | '\\')).count() == 2;
    if elsewhere(path) {
        return None;
    }
    let base = v["cwd"].as_str().filter(|c| !elsewhere(c)).map_or_else(|| around.here.to_path_buf(), PathBuf::from);
    let part = |e: &Value| Some((e["old_string"].as_str()?.to_string(), e["new_string"].as_str()?.to_string(), e["replace_all"] == true));
    let planned = match v["tool_name"].as_str().unwrap_or_default() {
        "Write" => input["content"].as_str().map(|c| Planned::Whole(c.into())),
        "Edit" => part(input).map(|p| Planned::Parts(vec![p])),
        "MultiEdit" => input["edits"].as_array().and_then(|l| l.iter().map(part).collect::<Option<Vec<_>>>()).map(Planned::Parts),
        _ => None,
    };
    Some(Change { path: base.join(path), planned: planned.unwrap_or(Planned::Unknown), who: v["session_id"].as_str().unwrap_or_default().chars().take(100).collect() })
}

/// The repository of a file, and whether it's another one than where this is run. A file that's in none only belongs here if it's below here: the rules of a
/// model aren't for what somebody has elsewhere on their computer.
fn repository_around(path: &Path, here: &Path) -> Option<(PathBuf, bool)> {
    let (near, top) = (path.ancestors().skip(1).find(|p| p.is_dir())?, folder::top_of(here));
    let own = folder::top_of(near);
    if own.join(".git").exists() {
        let other = own != top;
        return Some((own, other));
    }
    within(&top, path).map(|_| (top, false))
}

/// The path of a file from the top of its repository on. It can be one that isn't there yet, and none that only leads there by a link is taken.
fn within(top: &Path, path: &Path) -> Option<String> {
    let top = std::fs::canonicalize(top).ok()?;
    let (mut there, mut rest) = (path.to_path_buf(), vec![]);
    while !there.exists() {
        rest.push(there.file_name()?.to_os_string());
        there = there.parent()?.to_path_buf();
    }
    // the file itself can be a link, and then it's known by where that is
    let real = std::fs::canonicalize(&there).ok()?;
    let inner = rest.iter().rev().fold(real.strip_prefix(&top).ok()?.to_path_buf(), |p, r| p.join(r));
    code::tidy(&inner.to_string_lossy())
}

/// What's told of a file.
#[derive(Default)]
struct Told {
    path: String,
    objects: Vec<String>,
    owners: Vec<String>,
    /// Why it isn't to be changed like that.
    stops: Vec<String>,
    warns: Vec<String>,
    rules: Vec<String>,
    memories: Vec<String>,
}

/// Says what holds for a file before it's changed. Whatever goes wrong here itself is only said and stops nobody: whoever can't be told that something
/// is wrong isn't to be kept from working.
pub fn guard(a: &Ask, around: &Around, key: &str, ink: &Ink, out: &mut String) -> Result<u8> {
    let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| look(a, around, key)));
    let (t, who) = match found {
        Ok(Ok(Some(x))) => x,
        Ok(Ok(None)) => return Ok(0),
        Ok(Err(e)) => return Err(Stop(0, format!("The guard can't say anything about that, so nothing is stopped. {}", e.1))),
        Err(_) => return Err(Stop(0, "The guard broke, so nothing is stopped.".into())),
    };
    if a.json && !a.hook {
        *out += &json_text(&json!({ "path": t.path, "objects": t.objects, "owners": t.owners, "stops": t.stops, "warns": t.warns, "rules": t.rules, "memories": t.memories }));
        return Ok(if t.stops.is_empty() { 0 } else { STOPPED });
    }
    if !a.hook {
        *out += &format!("{}{}\n", ink.strong(&line(&t.path)), if t.objects.is_empty() { "  nothing in the model".into() } else { format!("  {}{}", line(&t.objects.join("; ")), if t.owners.is_empty() { String::new() } else { format!("  {}", ink.weak(&line(&t.owners.join(", ")))) }) });
        let mut part = |title: String, l: &[String]| if !l.is_empty() {
            *out += &format!("\n{title}\n");
            l.iter().for_each(|x| *out += &format!("  {}\n", line(x)));
        };
        part(ink.bad("Don't change it like that"), &t.stops);
        part(ink.fair("Look at"), &t.warns);
        part(ink.strong("Rules that hold here"), &t.rules);
        part(ink.strong("Remembered"), &t.memories);
        return Ok(if t.stops.is_empty() { 0 } else { STOPPED });
    }
    // what's told to an agent goes into what it reads, so it's short, and the same isn't told again and again
    let list = |title: &str, l: &[String], most: usize| if l.is_empty() { String::new() } else { format!("{title}\n{}\n", l.iter().take(most).map(|x| format!("- {}", line(x))).collect::<Vec<_>>().join("\n")) };
    if !t.stops.is_empty() {
        // this number is how a hook of Claude Code says no, and the agent gets to read why
        return Err(Stop(2, format!("{} wasn't changed.\n{}{}", line(&t.path), list("Why:", &t.stops, 10), list("Also:", &t.warns, 5)).trim_end().into()));
    }
    let text = [list("Look at:", &t.warns, 8), list("Rules that hold here:", &t.rules, 12), list("Remembered by others, as context and no rule:", &t.memories, 5)].concat();
    if text.is_empty() || data(around).is_ok_and(|d| work_kept::is_told(&d, &format!("{who}\n{}", t.path), &text, now_ms())) {
        return Ok(0);
    }
    let text = format!("About {}{}, from the architecture model:\n{text}", line(&t.path), if t.objects.is_empty() { String::new() } else { format!(" ({})", line(&t.objects.join("; "))) });
    *out += &format!("{}\n", json!({ "hookSpecificOutput": { "hookEventName": "PreToolUse", "additionalContext": text.trim_end() } }));
    Ok(0)
}

fn rule_told(r: &Rule) -> String {
    format!("{} ({}){}", r.name, r.severity.name().to_lowercase(), if r.why.trim().is_empty() { String::new() } else { format!(": {}", r.why) })
}

fn look(a: &Ask, around: &Around, key: &str) -> Result<Option<(Told, String)>> {
    let change = if a.hook {
        let mut s = String::new();
        std::io::stdin().take(MOST * 4).read_to_string(&mut s).map_err(|_| bad_file("What comes in isn't text."))?;
        let v: Value = serde_json::from_str(&s).map_err(|_| bad_file("What comes in isn't JSON."))?;
        match hooked(&v, around) {
            Some(c) => c,
            None => return Ok(None),
        }
    } else {
        let [f] = &a.of[..] else { return Err(wrongly("guard needs one file.")) };
        let after = a.text.as_deref().map(given).transpose()?;
        Change { path: around.here.join(f), planned: after.map_or(Planned::Unknown, Planned::Whole), who: String::new() }
    };
    let found = a.folder.as_ref().map_or_else(|| repository_around(&change.path, around.here), |f| Some((around.here.join(f), false)));
    let elsewhere = || if a.hook { Ok(None) } else { Err(wrongly(format!("{} isn't in the repository here, nor in another one that the model knows.", line(&change.path.to_string_lossy())))) };
    let Some((top, other)) = found else { return elsewhere() };
    // without knowing where it's from, another one could be anybody's
    if other && a.repository.is_none() && folder::origin(&top).url.is_none() {
        return elsewhere();
    }
    let Some(path) = within(&top, &change.path).filter(|p| !p.is_empty()) else { return elsewhere() };
    // what may hold a password isn't read, and then nobody can tell what would be in it
    let before = folder::text(&top, &path).ok();
    let after = if before.is_some() || !change.path.exists() { change.planned.after(before.as_deref().unwrap_or_default()) } else { None };
    let mut t = Told { path: path.clone(), ..Default::default() };
    let now = now_ms();
    let hold = |m: &Model, repository: &str, t: &mut Told, rules: &[(Id, Rule)]| {
        // the other files are only needed to find out where an import leads
        let all = if after.is_some() && rules.iter().any(|r| matches!(r.1.what(), Some(What::Imports { .. }))) {
            folder::look(&top, &std::sync::atomic::AtomicBool::new(false)).map(|t| t.files).unwrap_or_default()
        } else {
            vec![]
        };
        // a name can be wrong before there's anything in it
        let then = after.as_deref().or((!change.path.exists()).then_some(""));
        let (new, old) = work::judged(m, repository, &all, &path, before.as_deref(), then);
        let told = |b: &Breach| {
            let name = rules.iter().find(|r| r.0 == b.rule).map(|r| r.1.name.clone()).unwrap_or_default();
            let at = b.file.as_ref().and_then(|f| f.2).map(|n| format!(", line {n}")).unwrap_or_default();
            format!("“{name}” ({}): {}{at}", b.severity.name().to_lowercase(), b.text.plain())
        };
        for b in &new {
            if b.severity == Severity::High { t.stops.push(told(b)) } else { t.warns.push(format!("It'd break {}", told(b))) }
        }
        t.warns.extend(old.iter().take(5).map(|b| format!("Broken already: {}", told(b))));
        t.rules = rules.iter().map(|r| rule_told(&r.1)).collect();
    };
    let claim = |w: &Value, t: &mut Told| {
        let s = format!("{} works on that{}: “{}”", w["agent"].as_str().unwrap_or_default(), w["by"].as_str().filter(|b| *b != w["agent"]).map(|b| format!(" ({b})")).unwrap_or_default(), w["task"].as_str().unwrap_or_default());
        if w["alone"] == true { t.stops.push(format!("{s}. It asked that nobody else does meanwhile")) } else { t.warns.push(s) }
    };
    let note = |r: &Value| format!("{}{}", r["title"].as_str().unwrap_or_default(), match (r["text"].as_str().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" "), r["look"].as_str()) {
        (x, Some(_)) if x.is_empty() => " (to be checked)".into(),
        (x, None) if x.is_empty() => String::new(),
        (x, l) => format!(": {}{}", x.chars().take(200).collect::<String>(), if l.is_some() { " (to be checked)" } else { "" }),
    });
    if a.server {
        let s = Server::from_env(around.env, key)?;
        let own = which(a, around, &s.place()).ok().filter(|i| is_id(i));
        let q = |k: &str, v: &Option<String>| v.as_ref().map(|v| format!("&{k}={}", escaped(v))).unwrap_or_default();
        let repository = a.repository.clone().or_else(|| folder::origin(&top).url);
        let v = s.soon(&format!("/guard?path={}{}{}", escaped(&path), q("repository", &repository), q("session", &own)))?;
        if other && v["repository"].is_null() {
            return elsewhere();
        }
        let rules: BTreeMap<Id, Rule> = serde_json::from_value(v["rules"].clone()).map_err(|_| Stop(AWAY, "The server doesn't answer as one of Excalipanel does.".into()))?;
        t.objects = v["objects"].as_array().into_iter().flatten().filter_map(|o| o["path"].as_str().map(String::from)).collect();
        t.owners = v["owners"].as_array().into_iter().flatten().filter_map(|o| o.as_str().map(String::from)).collect();
        // what the rules are about isn't here, which only matters for those about the model, and these aren't looked at
        let m = Model { landscape: std::sync::Arc::new(Landscape { rules: rules.clone(), ..Default::default() }), ..Default::default() };
        let list: Vec<(Id, Rule)> = rules.into_iter().collect();
        hold(&m, v["repository"].as_str().unwrap_or_default(), &mut t, &list);
        v["others"].as_array().into_iter().flatten().for_each(|w| claim(w, &mut t));
        t.memories = v["memories"].as_array().into_iter().flatten().map(note).collect();
        return Ok(Some((t, change.who)));
    }
    let l = load::load(a, around, key)?;
    let (m, g) = (&l.project.model, Graph::new(&l.project.model));
    if other && a.repository.is_none() && folder::origin(&top).url.and_then(|u| code::repository_named(m, &u)).is_none() {
        return elsewhere();
    }
    let there = Ask { folder: Some(top.to_string_lossy().into_owned()), repository: a.repository.clone(), ..Default::default() };
    let repository = load::place(&there, around, m)?.repository.unwrap_or_default();
    let (all, own) = match data(around) {
        Ok(d) => (sessions(&l, &d), which(a, around, &format!("file:{}", key_of(&l))).ok()),
        Err(_) => (vec![], None),
    };
    let own: Vec<Id> = own.into_iter().collect();
    // whoever changes files is still there
    if a.hook && let (Ok(d), Some(w)) = (data(around), all.iter().find(|w| own.contains(&w.id) && w.is_on(now) && now - w.beat > work::BEAT / 2)) {
        let _ = work_kept::change(&d, &key_of(&l), now, |all| { if let Some(x) = all.iter_mut().find(|x| x.id == w.id) { x.beat = now } Ok(()) });
    }
    let x = work::guarded(&l.project, &g, Beside { memories: &l.project.memories, work: &all }, &repository, &path, &own, now);
    (t.objects, t.owners) = (x.objects.iter().map(|o| m.path_of(o)).collect(), x.owners);
    let rules: Vec<(Id, Rule)> = x.rules.iter().filter_map(|r| Some((r.clone(), m.landscape.rules.get(r)?.clone()))).collect();
    hold(m, &repository, &mut t, &rules);
    if let Some(after) = &after {
        t.warns.extend(on_hold(m, &path, before.as_deref().unwrap_or_default(), after));
    }
    x.claims.iter().for_each(|i| claim(&work::told(m, &all[*i], now), &mut t));
    let at = Now::new(m, &g);
    t.memories = x.memories.iter().map(|i| note(&memory::told(m, &at, &l.project.memories[*i], now))).collect();
    Ok(Some((t, change.who)))
}

/// What a change of a file would have the project need that was decided against.
fn on_hold(m: &Model, path: &str, before: &str, after: &str) -> Vec<String> {
    if manifests::kind_of(path).is_none() {
        return vec![];
    }
    let decided = |name: &str| m.technologies.values().find(|t| plain_name(&t.name) == plain_name(name)).and_then(|t| t.verdict.clone());
    let needs = |text: &str| -> BTreeMap<String, String> {
        let c = manifests::check(m, &[(path.to_string(), Ok(text.to_string()))], &decided);
        c.all.iter().filter(|x| x.is_on_hold()).map(|x| (x.name.clone(), x.verdict.as_ref().filter(|v| v.ring == Ring::Hold).map(|v| v.reason.clone()).unwrap_or_default())).collect()
    };
    let was = needs(before);
    needs(after).into_iter().filter(|(n, _)| !was.contains_key(n)).map(|(n, why)| format!("It'd need {n}, which is on hold{}", if why.is_empty() { String::new() } else { format!(": {why}") })).collect()
}

/// A value within an address.
fn escaped(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
