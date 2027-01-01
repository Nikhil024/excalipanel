//! Somebody's copy of a board. What they draw is there at once, and is sent as soon as it can be. What others draw is put together with what they
//! have here and isn't sent yet. There's no network in here: whoever has one takes [`Mirror::to_send`], and gives back what's told.
//!
//! The server takes a change only if nobody changed the same elements since [`Change::base`]. If somebody did, what they did is taken in first, and
//! all that's different after that is sent anew. So nothing is ever written over what nobody had seen.

use super::join::{element, fields, joined, same};
use super::steps::{between, put};
use crate::editor::{Editor, Snapshot};
use crate::model::{Element, new_id};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::sync::Arc;

pub type Id = String;

/// What's the matter with whoever sends more than this at once is that they have been away for long. It goes in parts then.
const AT_ONCE: usize = 2000;

/// What's asked of the server: these elements as they are now, and these not any more.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    pub id: Id,
    /// The number of the last change that whoever asks had seen.
    pub base: u64,
    pub elements: Vec<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gone: Vec<Id>,
    /// The colour of the paper.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper: Option<String>,
}

/// What the server tells: what's different since an earlier change, and by which ones that came.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct News {
    pub seq: u64,
    pub elements: Vec<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gone: Vec<Id>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper: Option<String>,
    /// The ids of what was asked for, so that whoever asked knows that it was done.
    pub done: Vec<Id>,
}

/// All of a board.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Whole {
    pub seq: u64,
    /// What the server's database is called.
    pub of: String,
    pub elements: Vec<Value>,
    pub paper: String,
}

/// What's kept on the computer for when there's no connection.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub seq: u64,
    pub known: Vec<Value>,
    pub paper: String,
    /// The drawing with what isn't sent yet.
    pub now: Vec<Value>,
    pub now_paper: String,
    pub sent: Vec<Change>,
}

type All = BTreeMap<Id, Arc<Element>>;

#[derive(Debug, Default)]
pub struct Mirror {
    pub seq: u64,
    /// As the server has it after that.
    known: All,
    paper: String,
    /// What was sent and has no answer yet, and what never got one: each can still have been done.
    sent: VecDeque<Change>,
    pub flying: bool,
    /// Nothing is sent before this was taken in.
    after: u64,
    pub can_change: bool,
    /// How many aren't sent, as of a state of the drawing.
    counted: Option<(u64, usize)>,
}

fn read(all: &[Value]) -> All {
    all.iter().filter_map(Element::from_json).map(|e| (e.id.clone(), Arc::new(e))).collect()
}

fn told(all: &All) -> Vec<Value> {
    all.values().map(|e| Value::Object(fields(e))).collect()
}

/// Elements in their order.
pub fn in_order(all: &[Value]) -> Snapshot {
    let mut l: Snapshot = read(all).into_values().collect();
    super::order::sort(&mut l);
    l
}

/// Whoever is being written in. What others wrote there goes in between.
pub struct Writing<'a> {
    pub id: &'a str,
    pub text: &'a mut String,
}

impl Mirror {
    /// One that has all that a board has, as it's shown in `ed`.
    pub fn of(seq: u64, ed: &Editor) -> Mirror {
        let (all, paper) = ed.settled();
        Mirror { seq, known: all.iter().map(|e| (e.id.clone(), e.clone())).collect(), paper: paper.into(), can_change: true, ..Default::default() }
    }

    pub fn again(k: &Kept) -> Mirror {
        Mirror { seq: k.seq, known: read(&k.known), paper: k.paper.clone(), sent: k.sent.iter().cloned().collect(), can_change: true, ..Default::default() }
    }

    pub fn kept(&self, ed: &Editor) -> Kept {
        let (all, paper) = ed.settled();
        let now = all.iter().map(|e| Value::Object(fields(e))).collect();
        Kept { seq: self.seq, known: told(&self.known), paper: self.paper.clone(), now, now_paper: paper.into(), sent: self.sent.iter().cloned().collect() }
    }

    fn different(&self, ed: &Editor) -> (BTreeMap<Id, Option<Arc<Element>>>, Option<String>) {
        let (now, paper) = ed.settled();
        let known: Snapshot = self.known.values().cloned().collect();
        (between(&known, now).into_iter().map(|(id, p)| (id, p.1)).collect(), (paper != self.paper).then(|| paper.into()))
    }

    /// How many elements the server doesn't have as they are here.
    pub fn waiting(&mut self, ed: &Editor) -> usize {
        let at = ed.together.as_ref().map_or(0, |s| s.changes);
        if let Some((_, n)) = self.counted.filter(|c| c.0 == at) {
            return n;
        }
        let (d, paper) = self.different(ed);
        let n = d.len() + usize::from(paper.is_some());
        self.counted = Some((at, n));
        n
    }

    /// Whether the server has all of it as it is here.
    pub fn is_sent(&self, ed: &Editor) -> bool {
        let (d, paper) = self.different(ed);
        d.is_empty() && paper.is_none()
    }

    /// What's to be sent next, if there's anything and nothing is on its way.
    pub fn to_send(&mut self, ed: &Editor) -> Option<Change> {
        if self.flying || !self.can_change || self.seq < self.after || self.waiting(ed) == 0 {
            return None;
        }
        let (d, paper) = self.different(ed);
        let mut c = Change { id: new_id(), base: self.seq, paper, ..Default::default() };
        // an arrow is no use without what it's attached to, but it's only missing for a moment
        for (id, e) in d.into_iter().take(AT_ONCE) {
            match e {
                Some(e) => c.elements.push(Value::Object(fields(&e))),
                None => c.gone.push(id),
            }
        }
        self.flying = true;
        self.sent.push_back(c.clone());
        if self.sent.len() > 20 {
            self.sent.pop_front();
        }
        Some(c)
    }

    /// Others were faster, so what they did has to be here first. `seq` is how far that is.
    pub fn was_late(&mut self, id: &str, seq: u64) {
        self.sent.retain(|c| c.id != id);
        (self.flying, self.after) = (false, seq);
    }

    /// The server did it, or it was done already. What came of it is told with everything else.
    pub fn was_done(&mut self, id: &str, seq: u64) {
        if self.sent.back().is_some_and(|c| c.id == id) {
            self.flying = false;
        }
        self.after = self.after.max(seq);
    }

    /// The images that the server has for certain, as something shows them there.
    pub fn images(&self) -> HashSet<Id> {
        self.known.values().filter_map(|e| e.file_id.clone()).collect()
    }

    /// What was sent and may have been done without anybody hearing of it.
    pub fn asked(&self) -> Vec<Id> {
        self.sent.iter().map(|c| c.id.clone()).collect()
    }

    /// Nobody knows whether it got there.
    pub fn got_no_answer(&mut self) {
        self.flying = false;
    }

    /// It can't be done at all. Gives how it's here, and has the drawing be as the server has it.
    pub fn give_up(&mut self, ed: &mut Editor) -> Snapshot {
        let mine = ed.settled().0.to_vec();
        self.sent.clear();
        self.flying = false;
        let (known, paper) = (self.known.values().cloned().collect::<Snapshot>(), self.paper.clone());
        ed.take_in(&mut |all| {
            *all = known.clone();
            super::order::sort(all);
        }, Some(&paper));
        if let Some(s) = &mut ed.together {
            (s.undo, s.redo) = (vec![], vec![]);
        }
        mine
    }

    /// Takes in what the server tells. `writing` is the text that's being written in, which isn't a part of the drawing yet. Gives the texts that
    /// two people wrote in at once, for which the size has to be found out.
    pub fn take(&mut self, n: &News, ed: &mut Editor, writing: Option<Writing>) -> Vec<Id> {
        if n.seq <= self.seq {
            return vec![];
        }
        let mut theirs: BTreeMap<Id, Option<Arc<Element>>> = read(&n.elements).into_iter().map(|(i, e)| (i, Some(e))).collect();
        theirs.extend(n.gone.iter().map(|i| (i.clone(), None)));
        self.own_done(&n.done);
        self.seq = n.seq;
        self.taken(theirs, n.paper.clone(), ed, writing)
    }

    /// What was sent and is done was seen by whoever changed it after that, so that's what both began with.
    fn own_done(&mut self, done: &[Id]) {
        for c in self.sent.iter().filter(|c| done.contains(&c.id)) {
            for (id, e) in read(&c.elements) {
                self.known.insert(id, e);
            }
            c.gone.iter().for_each(|i| drop(self.known.remove(i)));
            if let Some(p) = &c.paper {
                self.paper = p.clone();
            }
        }
        if self.sent.back().is_some_and(|c| done.contains(&c.id)) {
            self.flying = false;
        }
        self.sent.retain(|c| !done.contains(&c.id));
    }

    /// The same with all of it, as too much was missed to be told one by one. `done` are those of what was sent that the server knows of.
    pub fn take_whole(&mut self, w: &Whole, done: &[Id], ed: &mut Editor, writing: Option<Writing>) -> Vec<Id> {
        self.own_done(done);
        // whatever else was sent never got there
        self.sent.clear();
        self.flying = false;
        let all = read(&w.elements);
        let mut theirs: BTreeMap<Id, Option<Arc<Element>>> = self.known.keys().filter(|i| !all.contains_key(*i)).map(|i| (i.clone(), None)).collect();
        theirs.extend(all.into_iter().filter(|(i, e)| self.known.get(i).is_none_or(|k| !same(k, e))).map(|(i, e)| (i, Some(e))));
        (self.seq, self.after) = (w.seq, 0);
        self.taken(theirs, Some(w.paper.clone()), ed, writing)
    }

    fn taken(&mut self, theirs: BTreeMap<Id, Option<Arc<Element>>>, paper: Option<String>, ed: &mut Editor, writing: Option<Writing>) -> Vec<Id> {
        self.counted = None;
        let known = std::mem::take(&mut self.known);
        let mut odd: BTreeSet<Id> = BTreeSet::new();
        let held = writing.as_ref().map(|w| w.id.to_string());
        if let Some(w) = writing
            && let Some(Some(t)) = theirs.get(w.id)
        {
            let before = known.get(w.id).map(|e| e.source_text()).unwrap_or_default();
            if t.source_text() != before {
                *w.text = super::join::texts(before, t.source_text(), w.text);
            }
        }
        let paper_was = std::mem::take(&mut self.paper);
        let mine_paper = ed.settled().1.to_string();
        let mut take = |all: &mut Snapshot| {
            let here: BTreeMap<&str, &Arc<Element>> = all.iter().filter(|e| theirs.contains_key(&e.id)).map(|e| (e.id.as_str(), e)).collect();
            let mut new: BTreeMap<Id, Option<Arc<Element>>> = BTreeMap::new();
            for (id, t) in &theirs {
                let (base, mine) = (known.get(id), here.get(id.as_str()).copied());
                let mut e = joined(base, mine, t.as_ref());
                if e.is_none() && held.as_ref() == Some(id) {
                    // it's being written in, and nobody knows yet what comes of that
                    e = mine.cloned();
                }
                if let (Some(e), Some(m), Some(t)) = (&e, mine, t)
                    && e.is_text()
                    && e.source_text() != m.source_text()
                    && e.source_text() != t.source_text()
                {
                    odd.insert(id.clone());
                }
                new.insert(id.clone(), e);
            }
            put(all, new);
            let there: HashSet<Id> = all.iter().map(|e| e.id.clone()).collect();
            // what others took away is let go of by what's only here, and what was taken away here by what's new of theirs
            let gone: HashSet<Id> = theirs.iter().filter(|(i, t)| t.is_none() && !there.contains(*i)).map(|t| t.0.clone()).collect();
            let taken: HashSet<Id> = known.keys().filter(|i| !theirs.contains_key(*i) && !there.contains(*i)).cloned().collect();
            for e in all.iter_mut() {
                let (new, own) = (theirs.get(&e.id).is_some_and(Option::is_some), theirs.get(&e.id).map_or_else(|| known.get(&e.id).is_none_or(|k| !same(k, e)), |t| t.as_ref().is_none_or(|t| !same(t, e))));
                if own && !gone.is_empty() {
                    let_go(e, &gone);
                }
                if (new || own) && !taken.is_empty() {
                    let_go(e, &taken);
                }
            }
            odd.extend(beside(all, |id| match theirs.get(id) {
                Some(t) => t.is_some(),
                None => known.contains_key(id),
            }, theirs.values().flatten()));
        };
        let new_paper = paper.clone().filter(|p| *p != paper_was && mine_paper == paper_was);
        ed.take_in(&mut take, new_paper.as_deref());
        self.known = known;
        for (id, t) in theirs {
            match t {
                Some(t) => drop(self.known.insert(id, t)),
                None => drop(self.known.remove(&id)),
            }
        }
        self.paper = paper.unwrap_or(paper_was);
        odd.into_iter().collect()
    }
}

/// Two can begin to write in the same empty shape at once. The text that the server had first stays in it, and the one that's only here goes below it
/// instead of on top of the other. Gives the ids of those, as they have another width now.
fn beside<'a>(all: &mut Snapshot, there: impl Fn(&str) -> bool, new: impl Iterator<Item = &'a Arc<Element>>) -> Vec<Id> {
    let inside = |e: &Element| e.container_id.clone().filter(|_| e.is_text());
    let filled: HashSet<Id> = new.filter_map(|e| inside(e)).collect();
    if filled.is_empty() {
        return vec![];
    }
    let mut out = vec![];
    let moved: Vec<(usize, Id)> = all.iter().enumerate().filter(|(_, e)| !there(&e.id)).filter_map(|(i, e)| Some((i, inside(e).filter(|c| filled.contains(c))?))).collect();
    for (i, c) in moved {
        let Some(k) = all.iter().position(|e| e.id == c) else { continue };
        let b = crate::shape::scene_bounds(&all[k]);
        let t = Arc::make_mut(&mut all[i]);
        (t.container_id, t.x, t.y) = (None, b.x1, b.y2 + 8.0);
        t.touch();
        let id = t.id.clone();
        let shape = Arc::make_mut(&mut all[k]);
        shape.remove_bound(&id);
        shape.touch();
        out.push(id);
    }
    out
}

/// Has an element not refer to what isn't there any more.
fn let_go(e: &mut Arc<Element>, gone: &HashSet<Id>) {
    let held = |i: Option<&Id>| i.is_some_and(|i| gone.contains(i));
    let bound = |b: &Option<crate::model::Binding>| b.as_ref().is_some_and(|b| gone.contains(&b.element_id));
    let listed = e.bound_elements.iter().flatten().any(|b| gone.contains(&b.id));
    if !(held(e.container_id.as_ref()) || held(e.frame_id.as_ref()) || bound(&e.start_binding) || bound(&e.end_binding) || listed) {
        return;
    }
    let e = Arc::make_mut(e);
    e.container_id = e.container_id.take().filter(|i| !gone.contains(i));
    e.frame_id = e.frame_id.take().filter(|i| !gone.contains(i));
    e.start_binding = e.start_binding.take().filter(|b| !gone.contains(&b.element_id));
    e.end_binding = e.end_binding.take().filter(|b| !gone.contains(&b.element_id));
    if let Some(l) = &mut e.bound_elements {
        l.retain(|b| !gone.contains(&b.id));
    }
    e.touch();
}

/// An element with more in each other than this can't be, as a copy of a board has it in something more, which couldn't be read any more then.
const DEEPEST: usize = 40;
/// Nothing was changed more often than this. With a higher number nobody could say any more that they changed it after that.
pub const OFTEN: i64 = 1 << 50;

fn deep(v: &Value) -> usize {
    match v {
        Value::Array(l) => 1 + l.iter().map(deep).max().unwrap_or(0),
        Value::Object(m) => 1 + m.values().map(deep).max().unwrap_or(0),
        _ => 0,
    }
}

/// Whether the server can take this as an element. What's in it is anybody's.
pub fn checked(v: &Value, most: usize) -> Result<Element, &'static str> {
    let f = v.as_object().ok_or("An element isn't one.")?;
    let e = element(f).ok_or("An element can't be read.")?;
    let fine = !e.id.is_empty() && e.id.len() <= 64 && e.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if f.get("id").and_then(Value::as_str) != Some(&e.id) || !fine {
        return Err("An element has an id that can't be.");
    }
    if e.is_deleted {
        return Err("What's deleted is sent by its id.");
    }
    if !e.points.iter().flatten().chain(&e.pressures).all(|n| n.is_finite()) || [e.x, e.y, e.width, e.height].iter().any(|n| n.abs() > 1e7) {
        return Err("An element is at a place that can't be.");
    }
    if !(0..=OFTEN).contains(&e.version) {
        return Err("An element was changed more often than can be.");
    }
    if deep(v) > DEEPEST {
        return Err("An element has too much in each other.");
    }
    if serde_json::to_string(v).map_or(usize::MAX, |s| s.len()) > most {
        return Err("An element is too large.");
    }
    Ok(e)
}
