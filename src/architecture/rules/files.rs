//! Rules about code: words in files, the names of files, and what's imported. Nothing is run, and what a rule finds in a file isn't told
//! but for where it is.

use super::{Breach, Except, MOST_RULES, Outcome, Rule, State, What, in_order};
use super::model::text;
use crate::architecture::code::{Finder, Glob, Lang, Tree, imports, leads_to, pattern};
use crate::architecture::{Id, Model};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Lines that are longer are only looked at up to here. They were made by a program.
const LONGEST: usize = 5000;
/// So many examples are told of files that weren't read.
const EXAMPLES: usize = 5;
/// So often one rule is told of in one file, and in all of them before it's no longer counted.
const IN_ONE: usize = 100;
const IN_ALL: usize = 20_000;

/// A repository that's looked at.
pub struct Source {
    pub repository: Id,
    pub tree: Arc<Tree>,
    /// Only these files, if it isn't all of them.
    pub only: Option<Vec<String>>,
}

/// Gives the text of a file, or why it isn't read.
pub type Read<'a> = dyn Fn(&Id, &str) -> Result<String, &'static str> + Sync + 'a;

enum Ready {
    Text { never: Option<Regex>, always: Option<Regex> },
    Names { like: Regex, not: bool },
    Imports { paths: Option<Glob>, modules: Vec<String>, only: bool },
}

struct One<'a> {
    id: &'a Id,
    rule: &'a Rule,
    files: Glob,
    what: Ready,
    except: Vec<(&'a str, Glob, &'a Except)>,
    count: AtomicUsize,
}

fn ready<'a>(id: &'a Id, rule: &'a Rule) -> Option<One<'a>> {
    let some = |s: &str| if s.is_empty() { None } else { pattern(s).ok() };
    let (files, what) = match rule.what()? {
        What::Text { files, never, always } => (files, Ready::Text { never: some(never), always: some(always) }),
        What::FileNames { files, like, not } => (files, Ready::Names { like: pattern(like).ok()?, not: *not }),
        What::Imports { files, paths, modules, only } => {
            let modules = modules.iter().map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect();
            (files, Ready::Imports { paths: Glob::new(paths).ok().filter(|g| !g.is_empty()), modules, only: *only })
        }
        _ => return None,
    };
    let except = rule.except.iter().filter_map(|(k, e)| Some((k.as_str(), Glob::new(k).ok()?, e))).collect();
    Some(One { id, rule, files: Glob::new(files).ok()?, what, except, count: AtomicUsize::new(0) })
}

/// Whether a module is one that's named, or is in it. A `*` at the end stands for whatever follows.
fn is_module(what: &str, name: &str) -> bool {
    match name.strip_suffix('*') {
        Some(start) => what.starts_with(start),
        None => what.strip_prefix(name).is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '.', ':', '\\'])),
    }
}

impl One<'_> {
    fn put(&self, out: &mut Vec<Breach>, repository: &Id, file: &str, line: Option<usize>, more: &str, t: crate::architecture::findings::Text) {
        if self.count.fetch_add(1, Ordering::Relaxed) >= IN_ALL {
            return;
        }
        let except = self.except.iter().find(|e| e.0 == file || e.1.fits(file)).map(|e| e.2.clone());
        let key = format!("{}:{repository}:{file}:{more}", self.id);
        out.push(Breach { rule: self.id.clone(), severity: self.rule.severity, key, text: t, objects: vec![], connections: vec![], file: Some((repository.clone(), file.into(), line)), except });
    }

    /// Looks at the name of a file. Says whether that's all there's to it.
    fn name(&self, out: &mut Vec<Breach>, repository: &Id, file: &str) -> bool {
        let Ready::Names { like, not } = &self.what else { return false };
        let name = file.rsplit('/').next().unwrap_or(file);
        if like.is_match(name) == *not {
            let v = [("name", name.to_string()), ("like", like.to_string())];
            self.put(out, repository, file, None, "", if *not { text("arch.breach_file_not", "The name “{name}” looks like {like}", &v) } else { text("arch.breach_file", "The name “{name}” doesn't look like {like}", &v) });
        }
        true
    }

    fn body(&self, out: &mut Vec<Breach>, repository: &Id, finder: &Finder, file: &str, body: &str, taken: &mut Option<Vec<(String, usize, Option<String>)>>) {
        match &self.what {
            Ready::Names { .. } => {}
            Ready::Text { never, always } => {
                if let Some(r) = never {
                    let lines = body.lines().enumerate().filter(|(_, l)| { let mut n = l.len().min(LONGEST); while !l.is_char_boundary(n) { n -= 1 } r.is_match(&l[..n]) });
                    // known by which of several it is, as its line changes with all that's written above
                    for (n, (i, _)) in lines.take(IN_ONE).enumerate() {
                        self.put(out, repository, file, Some(i + 1), &(n + 1).to_string(), text("arch.breach_never", "{file} has what mustn't be in it, as {like}", &[("file", file.into()), ("like", r.to_string())]));
                    }
                }
                if let Some(r) = always.as_ref().filter(|r| !r.is_match(body) && !body.lines().any(|l| r.is_match(l))) {
                    self.put(out, repository, file, None, "always", text("arch.breach_always", "{file} doesn't have what has to be in it, as {like}", &[("file", file.into()), ("like", r.to_string())]));
                }
            }
            Ready::Imports { paths, modules, only } => {
                let Some(lang) = Lang::of(file) else { return };
                let all = taken.get_or_insert_with(|| imports(lang, body).into_iter().map(|i| { let to = leads_to(finder, lang, file, &i.what); (i.what, i.line, to) }).collect());
                for (what, line, to) in all.iter().take(5000) {
                    let named = modules.iter().any(|m| is_module(what, m));
                    let there = paths.as_ref().is_some_and(|p| to.as_ref().map_or_else(|| p.fits(&what.replace("::", "/")), |t| p.fits(t)));
                    let own = to.as_ref().is_some_and(|t| t == file || self.files.fits(t) && !self.files.is_empty());
                    let bad = if *only { to.is_some() && !there && !own && !named } else { named || there && !own };
                    if bad {
                        let v = [("file", file.to_string()), ("what", what.clone()), ("to", to.clone().unwrap_or_default())];
                        let t = match to {
                            Some(t) if t != what => text("arch.breach_import_to", "{file} imports {what}, which is {to}", &v),
                            _ => text("arch.breach_import", "{file} imports {what}", &v),
                        };
                        self.put(out, repository, file, Some(*line), what, t);
                    }
                }
            }
        }
    }
}

/// Looks at all rules about code. `stop` ends it early, with what was found by then.
pub fn check_code(m: &Model, sources: &[Source], read: &Read, stop: &AtomicBool) -> Outcome {
    let mut out = Outcome::default();
    let mut all: Vec<One> = vec![];
    for (id, r) in in_order(m).into_iter().take(MOST_RULES) {
        let state = match (r.off, r.trouble(m)) {
            (true, _) => State::Off,
            (_, Some(t)) => State::Unclear(t),
            _ if !r.is_of_code() => continue,
            _ if sources.is_empty() => State::NoCode,
            _ => {
                all.extend(ready(id, r));
                continue;
            }
        };
        if state == State::Off || state == State::NoCode || r.is_of_code() {
            out.states.insert(id.clone(), state);
        }
    }
    let mut found: BTreeMap<&Id, Vec<Breach>> = all.iter().map(|o| (o.id, vec![])).collect();
    for s in sources.iter().filter(|_| !all.is_empty()) {
        out.cut |= s.tree.cut;
        let files: Vec<&String> = match &s.only {
            Some(l) => l.iter().filter(|f| s.tree.is_file(f)).collect(),
            None => s.tree.files.iter().collect(),
        };
        out.files += files.len();
        let finder = Finder::new(&s.tree);
        // several at a time, as nearly all of it is waiting for the disk and looking through texts
        let next = AtomicUsize::new(0);
        let (all, files, finder) = (&all, &files, &finder);
        type Part = (Vec<Breach>, BTreeMap<&'static str, (usize, Vec<String>)>);
        let work = || -> Part {
            let (mut l, mut left): Part = Default::default();
            loop {
                let from = next.fetch_add(64, Ordering::Relaxed);
                if from >= files.len() || stop.load(Ordering::Relaxed) {
                    return (l, left);
                }
                for f in &files[from..(from + 64).min(files.len())] {
                    if stop.load(Ordering::Relaxed) {
                        return (l, left);
                    }
                    let asked: Vec<&One> = all.iter().filter(|o| o.files.fits(f)).filter(|o| !o.name(&mut l, &s.repository, f)).collect();
                    let asked: Vec<&One> = asked.into_iter().filter(|o| !matches!(o.what, Ready::Imports { .. }) || Lang::of(f).is_some()).collect();
                    if asked.is_empty() {
                        continue;
                    }
                    match read(&s.repository, f) {
                        Ok(body) => {
                            let mut taken = None;
                            asked.iter().for_each(|o| o.body(&mut l, &s.repository, finder, f, &body, &mut taken));
                        }
                        Err(why) => {
                            let e: &mut (usize, Vec<String>) = left.entry(why).or_default();
                            e.0 += 1;
                            e.1.push(f.to_string());
                        }
                    }
                }
            }
        };
        let threads = if cfg!(target_arch = "wasm32") || files.len() < 200 { 1 } else { std::thread::available_parallelism().map_or(2, |n| n.get().min(8)) };
        let parts: Vec<Part> = if threads == 1 {
            vec![work()]
        } else {
            std::thread::scope(|t| {
                let all: Vec<_> = (0..threads).map(|_| t.spawn(work)).collect();
                all.into_iter().filter_map(|h| h.join().ok()).collect()
            })
        };
        for (l, left) in parts {
            l.into_iter().for_each(|b| if let Some(x) = all.iter().find(|o| o.id == &b.rule) { found.entry(x.id).or_default().push(b) });
            for (why, (n, some)) in left {
                let e = out.left_out.entry(why).or_default();
                e.0 += n;
                e.1.extend(some);
            }
        }
    }
    for e in out.left_out.values_mut() {
        e.1.sort();
        e.1.truncate(EXAMPLES);
    }
    for o in &all {
        let mut l = found.remove(o.id).unwrap_or_default();
        l.sort_by(|a, b| a.file.cmp(&b.file).then_with(|| a.key.cmp(&b.key)));
        // each key is only there once, also if a file imports the same twice
        l.dedup_by(|a, b| a.key == b.key);
        out.cut |= o.count.load(Ordering::Relaxed) > IN_ALL;
        out.put(o.id, o.rule, l);
    }
    out.sort(m);
    out
}
