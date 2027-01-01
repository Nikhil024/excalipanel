//! Holds the code and the model against each other and against the rules.

use super::load::{Loaded, place};
use super::told::{self, Ink, line};
use super::{Around, Ask, FOUND, Result, files_of, inside, json_text, put, wrongly};
use excalidraw_rs::architecture::code::{Against, State as Came, Tree, against};
use excalidraw_rs::architecture::findings::Severity;
use excalidraw_rs::architecture::radar::{Ring, Verdicts};
use excalidraw_rs::architecture::rules::told::{Item, as_json, github, gitlab, items, sarif, state_word};
use excalidraw_rs::architecture::rules::{Outcome, Source, State, check_code, check_model, in_order};
use excalidraw_rs::architecture::{Graph, Kind, Model, manifests, plain_name};
use excalidraw_rs::folder;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// What's made with something that was decided against, by the files that say what's needed.
fn on_hold(m: &Model, root: &std::path::Path, t: &Tree) -> Vec<Item> {
    let decided = |name: &str| m.technologies.values().find(|t| plain_name(&t.name) == plain_name(name)).and_then(|t| t.verdict.clone());
    if !m.technologies.values().any(|t| t.verdict.as_ref().is_some_and(|v| v.ring == Ring::Hold)) {
        return vec![];
    }
    let files: Vec<(String, std::result::Result<String, String>)> = t.files.iter().filter(|f| manifests::kind_of(f).is_some()).take(manifests::MOST_FILES).map(|f| (f.clone(), folder::text(root, f).map_err(String::from))).collect();
    let c = manifests::check(m, &files, &decided);
    let mut out = vec![];
    for x in c.all.iter().filter(|x| x.is_on_hold() && !x.is_dev()) {
        let files: BTreeSet<&String> = x.needs.iter().map(|n| &n.file).collect();
        for f in files {
            let line = files_line(root, f, &x.needs.iter().filter(|n| n.file == *f).map(|n| n.name.as_str()).collect::<Vec<_>>());
            out.push(Item {
                check: "technology/on-hold".into(), title: "Technologies on hold".into(), why: x.verdict.as_ref().map(|v| v.reason.clone()).unwrap_or_default(), severity: Severity::Medium,
                message: format!("{f} needs {}, which is on hold", x.name), file: Some((f.clone(), line)), objects: vec![], key: format!("technology/on-hold:{f}:{}", plain_name(&x.name)), left: None,
            });
        }
    }
    out
}

/// The first line of a file that has one of these words.
fn files_line(root: &std::path::Path, file: &str, words: &[&str]) -> Option<usize> {
    let t = folder::text(root, file).ok()?;
    t.lines().position(|l| words.iter().any(|w| l.contains(w))).map(|i| i + 1)
}

struct Found {
    rules: Outcome,
    against: Option<Against>,
    items: Vec<Item>,
    folder: String,
    /// Why the code wasn't looked at, if it wasn't.
    without: Option<String>,
}

fn look(a: &Ask, around: &Around, l: &Loaded, g: &Graph) -> Result<Found> {
    let m = &l.project.model;
    let both = a.rules == a.code;
    let mut out = Found { rules: Outcome::default(), against: None, items: vec![], folder: String::new(), without: None };
    let shared = Verdicts::new();
    if both || a.rules {
        out.rules = check_model(m, g, &shared);
    }
    let p = place(a, around, m)?;
    let tree = Arc::new(folder::look(&p.folder, &AtomicBool::new(false)).map_err(|e| super::bad_file(format!("{} can't be looked through: {e}.", p.folder.display())))?);
    out.folder = p.folder.display().to_string();
    let only = if a.changed.is_empty() { None } else { Some(files_of(&a.changed)?.iter().filter_map(|f| inside(&p.folder, around, f)).collect::<Vec<_>>()) };
    let name = p.repository.clone().unwrap_or_default();
    if both || a.rules {
        let read = |_: &String, f: &str| folder::text(&p.folder, f);
        let c = check_code(m, &[Source { repository: name.clone(), tree: tree.clone(), only: only.clone() }], &read, &AtomicBool::new(false));
        out.rules = std::mem::take(&mut out.rules).and(c);
        let at = |id: &String| l.places.get(id).cloned();
        out.items.extend(items(m, &out.rules, &at));
        out.items.extend(on_hold(m, &p.folder, &tree).into_iter().filter(|i| only.as_ref().is_none_or(|o| i.file.as_ref().is_some_and(|f| o.contains(&f.0)))));
    }
    if both || a.code {
        match p.repository {
            None if m.landscape.code.repositories.is_empty() => out.without = Some("nothing in the model says where it is in the code".into()),
            None => out.without = Some("it isn't known which repository of the model this is. Say it with --repository".into()),
            Some(r) => {
                let x = against(m, &BTreeMap::from([(r, tree)]));
                for d in &x.dead {
                    let path = m.path_of(&d.object);
                    out.items.push(Item {
                        check: "code/gone".into(), title: "Places in the code that lead nowhere".into(), why: "Whoever looks for it by the model doesn't find it. Say where it is now, or that it was removed.".into(), severity: Severity::Medium,
                        message: format!("“{path}” says that it's at {}, and there's nothing", d.place.told()), file: l.places.get(&d.object).cloned().map(|(f, n)| (f, Some(n))), objects: vec![(d.object.clone(), m.name_of(Kind::Object, &d.object))],
                        key: format!("code/gone:{path}:{}", d.place.told()), left: None,
                    });
                }
                out.against = Some(x);
            }
        }
    }
    let order = |i: &Item| (i.severity, i.check.clone(), i.file.clone(), i.key.clone());
    out.items.sort_by_cached_key(order);
    Ok(out)
}

pub fn check(a: &Ask, around: &Around, l: &Loaded, g: &Graph, ink: &Ink, out: &mut String) -> Result<u8> {
    let fail_on = match a.fail_on.as_deref() {
        None | Some("high") => Some(Severity::High),
        Some("medium") => Some(Severity::Medium),
        Some("low") => Some(Severity::Low),
        Some("never") => None,
        Some(f) => return Err(wrongly(format!("--fail-on is high, medium, low or never, and not {}.", line(f)))),
    };
    if a.least.is_some() && a.rules && !a.code {
        return Err(wrongly("--least is about the code, and --rules looks only at the rules."));
    }
    let form = a.form.as_deref().unwrap_or(if a.json { "json" } else { "text" });
    if !["text", "json", "sarif", "github", "gitlab"].contains(&form) {
        return Err(wrongly(format!("There's no form {}. See excalipanel-cli help check.", line(form))));
    }
    let f = look(a, around, l, g)?;
    let m = &l.project.model;
    let number = f.against.as_ref().and_then(Against::number);
    // if nobody could look, it isn't so much either. With nothing to look for there's nothing that's too low
    let few = a.least.filter(|n| *n > 0 && (f.without.is_some() || number.is_some_and(|x| x < *n)));
    let bad = f.items.iter().filter(|i| i.left.is_none() && fail_on.is_some_and(|s| i.severity <= s)).count();
    // one that nobody can look at isn't kept
    let unclear = fail_on.is_some() && f.rules.states.values().any(|s| matches!(s, State::Unclear(_)));
    let failed = bad > 0 || few.is_some() || unclear;
    let text = match form {
        "sarif" => json_text(&sarif(&f.items, env!("CARGO_PKG_VERSION"), &l.name)),
        "github" => {
            let mut t = github(&f.items, &l.name);
            if let Some(least) = few {
                let n = number.map_or("It isn't known how much".into(), |n| format!("{n} of 100"));
                t += &format!("::error title=The model and the code::{n} of the model is in the code, and {least} are wanted\n");
            }
            t
        }
        "gitlab" => json_text(&gitlab(&f.items, &l.name)),
        "json" => json_text(&whole(m, &f, a.all, failed)),
        _ => told_as_text(a, m, &f, ink, failed, few),
    };
    put(a, around, &text, out)?;
    if a.output.is_some() {
        *out += &format!("{} found, {}.\n", f.items.iter().filter(|i| i.left.is_none()).count(), if failed { "which is too much" } else { "which is fine" });
    }
    Ok(if failed { FOUND } else { 0 })
}

fn whole(m: &Model, f: &Found, all: bool, failed: bool) -> Value {
    let mut v = json!({
        "failed": failed, "folder": f.folder,
        "found": f.items.iter().filter(|i| all || i.left.is_none()).map(as_json).collect::<Vec<_>>(),
        "rules": in_order(m).into_iter().map(|(id, r)| { let (s, more) = f.rules.states.get(id).map_or(("no-code", None), state_word); json!({ "id": id, "name": r.name, "severity": r.severity, "state": s, "more": more }) }).collect::<Vec<_>>(),
        "lookedAt": { "objects": f.rules.objects, "connections": f.rules.connections, "files": f.rules.files, "leftOut": f.rules.left_out.iter().map(|(w, (n, l))| json!({ "why": w, "count": n, "such": l })).collect::<Vec<_>>(), "all": !f.rules.cut },
    });
    if let Some(x) = &f.against {
        v["code"] = json!({
            "number": x.number(), "found": x.found, "counted": x.counted, "all": !x.cut,
            "objects": x.rows.iter().map(|r| json!({ "id": r.object, "path": m.path_of(&r.object), "state": r.state.id(), "at": r.place.as_ref().map(|p| p.told()) })).collect::<Vec<_>>(),
            "new": x.new.iter().map(|n| json!({ "path": n.path, "type": n.kind, "name": n.name, "by": n.by, "in": n.parent })).collect::<Vec<_>>(),
        });
    }
    if let Some(w) = &f.without {
        v["withoutCode"] = json!(w);
    }
    v
}

fn told_as_text(a: &Ask, m: &Model, f: &Found, ink: &Ink, failed: bool, few: Option<u32>) -> String {
    let mut out = String::new();
    let mut last = "";
    for i in f.items.iter().filter(|i| a.all || i.left.is_none()) {
        if i.check != last {
            let word = match i.severity {
                Severity::High => ink.bad("high  "),
                Severity::Medium => ink.fair("medium"),
                Severity::Low => ink.weak("low   "),
            };
            out += &format!("{}{word} {}\n", if last.is_empty() { "" } else { "\n" }, ink.strong(&line(&i.title)));
            if !i.why.is_empty() {
                out += &format!("       {}\n", ink.weak(&line(&i.why)));
            }
            last = &i.check;
        }
        let at = i.file.as_ref().map(|(f, l)| format!("{}{}: ", line(f), l.map(|l| format!(":{l}")).unwrap_or_default())).unwrap_or_default();
        // a message that names the file has no need of it twice
        let message = line(&i.message);
        out += &format!("  {at}{message}\n");
        if let Some(l) = &i.left {
            out += &ink.weak(&format!("    left as it is: {}\n", line(l)));
        }
    }
    if !out.is_empty() {
        out.push('\n');
    }
    if let Some(x) = &f.against {
        out += &match x.number() {
            Some(n) => format!("In the code: {} ({} of {} things of the model were found).\n", ink.strong(&format!("{n} of 100")), x.found, x.counted),
            None => "In the code: nothing in the model is to be looked for there.\n".into(),
        };
        let unknown: Vec<String> = x.rows.iter().filter(|r| r.state == Came::Unknown).take(8).map(|r| line(&m.path_of(&r.object))).collect();
        if !unknown.is_empty() {
            let n = x.rows.iter().filter(|r| r.state == Came::Unknown).count();
            out += &format!("  Doesn't say where it is: {}{}\n", unknown.join(", "), if n > 8 { format!(" and {} more", n - 8) } else { String::new() });
        }
        if !x.new.is_empty() {
            let l: Vec<String> = x.new.iter().take(8).map(|n| if n.path.is_empty() { "/".into() } else { line(&n.path) }).collect();
            out += &format!("  Not in the model: {}{}\n", l.join(", "), if x.new.len() > 8 { format!(" and {} more", x.new.len() - 8) } else { String::new() });
        }
        if x.cut {
            out += "  There's more in the folder than what was looked at.\n";
        }
    }
    if let Some(w) = &f.without {
        out += &format!("The code wasn't held against the model, as {w}.\n");
    }
    if a.rules == a.code || a.rules {
        let n = |s: &dyn Fn(&State) -> bool| f.rules.states.values().filter(|x| s(x)).count();
        let (kept, broken, off) = (n(&|s| *s == State::Kept), n(&|s| matches!(s, State::Broken(_))), n(&|s| *s == State::Off));
        out += &format!("Rules: {} kept, {} broken{}. Looked at: {} objects, {} connections, {} files.\n", kept, broken, if off > 0 { format!(", {off} off") } else { String::new() }, f.rules.objects, f.rules.connections, f.rules.files);
        for (id, s) in &f.rules.states {
            if let (State::Unclear(t), Some(r)) = (s, m.landscape.rules.get(id)) {
                out += &format!("  “{}” can't be told, as {}.\n", line(&r.name), line(&t.plain()));
            }
        }
        for (why, (n, l)) in &f.rules.left_out {
            out += &ink.weak(&format!("  Not read, as it {why}: {n}, such as {}\n", l.iter().map(|x| told::line(x)).collect::<Vec<_>>().join(", ")));
        }
        if f.rules.cut {
            out += "  There's more than what's told here.\n";
        }
    }
    if let Some(n) = few {
        let text = if f.without.is_some() { format!("It isn't known whether {n} of 100 of the model is in the code.") } else { format!("Less than {n} of 100 of the model is in the code.") };
        out += &format!("{}\n", ink.bad(&text));
    }
    out += &format!("{}\n", if failed { ink.bad("Something has to be mended.") } else { ink.good("All is well.") });
    out
}
