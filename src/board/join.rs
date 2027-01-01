//! Puts together what two people did to the same element, without either of them losing it: what only one changed is as that one has it. If both
//! changed the same, it's decided by the numbers that elements have for that, so it comes out the same for everybody. Words that were typed are
//! never thrown away: those of both stay.

use crate::model::Element;
use serde_json::{Map, Value};
use std::sync::Arc;

pub type Fields = Map<String, Value>;

/// What's only about how often and when something was changed.
const COUNTS: [&str; 3] = ["version", "versionNonce", "updated"];
/// Fields that only make sense together.
const LINE: [&str; 11] = ["x", "y", "width", "height", "angle", "points", "pressures", "startBinding", "endBinding", "elbowed", "fixedSegments"];
const BOX: [&[&str]; 3] = [&["x", "y"], &["width", "height", "baseHeight", "crop"], &["angle"]];
/// What's shown of a text goes by what was typed.
const TEXTS: [&str; 2] = ["originalText", "text"];
/// So many words are compared. Of longer texts one comes after the other.
const MOST_WORDS: usize = 3000;

/// An element as it's sent: all that it has, with its place among the others.
pub fn fields(e: &Element) -> Fields {
    let mut v = e.to_json();
    v["index"] = e.extra.get("index").cloned().unwrap_or(Value::Null);
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

pub fn element(f: &Fields) -> Option<Element> {
    Element::from_json(&Value::Object(f.clone()))
}

/// Whether two are the same but for when they were changed.
pub fn same(a: &Element, b: &Element) -> bool {
    if std::ptr::eq(a, b) || a == b {
        return true;
    }
    let (mut a, mut b) = (fields(a), fields(b));
    COUNTS.iter().for_each(|k| {
        a.remove(*k);
        b.remove(*k);
    });
    a.retain(|_, v| !v.is_null());
    b.retain(|_, v| !v.is_null());
    a == b
}

/// Whether `a` counts more than `b` if they can't be put together: the one that was changed more often, and then the smaller random number.
pub fn counts_more(a: &Element, b: &Element) -> bool {
    (a.version, std::cmp::Reverse(a.version_nonce), &a.id) > (b.version, std::cmp::Reverse(b.version_nonce), &b.id)
}

/// Whether somebody typed something in it since.
pub fn typed(before: Option<&Element>, now: &Element) -> bool {
    let text = |e: &Element| e.is_text().then(|| e.source_text().trim().to_string()).or_else(|| e.name.clone()).unwrap_or_default();
    let now = text(now);
    !now.is_empty() && before.is_none_or(|b| text(b) != now)
}

/// What comes of an element that was `base` if one made it `mine` and somebody else `theirs`. Nothing is for one that's not there, or not any more.
pub fn joined(base: Option<&Arc<Element>>, mine: Option<&Arc<Element>>, theirs: Option<&Arc<Element>>) -> Option<Arc<Element>> {
    let is = |a: Option<&Arc<Element>>, b: Option<&Arc<Element>>| match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => same(a, b),
        _ => false,
    };
    if is(mine, theirs) || is(mine, base) {
        return theirs.cloned();
    }
    if is(theirs, base) {
        return mine.cloned();
    }
    let (m, t) = match (mine, theirs) {
        // deleting counts more than moving or colouring, but not more than what somebody wrote
        (None, Some(t)) => return typed(base.map(|b| &**b), t).then(|| t.clone()),
        (Some(m), None) => return typed(base.map(|b| &**b), m).then(|| m.clone()),
        (Some(m), Some(t)) => (m, t),
        (None, None) => return None,
    };
    let all = both(&base.map(|b| fields(b)).unwrap_or_default(), &fields(m), &fields(t), counts_more(m, t));
    // whatever came from elsewhere may not be one any more. Then it's as the one that counts more has it
    let Some(mut e) = element(&all) else { return Some(if counts_more(m, t) { m } else { t }.clone()) };
    e.version = m.version.max(t.version);
    e.touch();
    Some(Arc::new(e))
}

fn both(base: &Fields, mine: &Fields, theirs: &Fields, mine_first: bool) -> Fields {
    let mut out = if mine_first { mine.clone() } else { theirs.clone() };
    let get = |m: &Fields, k: &str| m.get(k).filter(|v| !v.is_null()).cloned();
    let mut put = |k: &str, v: Option<Value>| match v {
        Some(v) => drop(out.insert(k.into(), v)),
        None => drop(out.remove(k)),
    };
    let has_points = |m: &Fields| m.contains_key("points");
    let line = [&LINE[..]];
    let groups: &[&[&str]] = if has_points(mine) || has_points(theirs) { &line } else { &BOX };
    for g in groups {
        let of = |m: &Fields| g.iter().map(|k| get(m, k)).collect::<Vec<_>>();
        let (b, m, t) = (of(base), of(mine), of(theirs));
        let chosen = if m == b || t != b && !mine_first { t } else { m };
        g.iter().zip(chosen).for_each(|(k, v)| put(k, v));
    }
    let source = |m: &Fields| TEXTS.iter().find_map(|k| m.get(*k).and_then(Value::as_str).map(str::to_string));
    if let (Some(m), Some(t)) = (source(mine), source(theirs)) {
        let b = source(base).unwrap_or_default();
        let whole = if mine_first { texts(&b, &m, &t) } else { texts(&b, &t, &m) };
        // as it's shown already if it's that of one of them
        let shown = [mine, theirs].into_iter().find(|f| source(f).as_ref() == Some(&whole)).and_then(|f| get(f, "text"));
        put("text", Some(shown.unwrap_or_else(|| whole.clone().into())));
        put("originalText", Some(whole.into()));
    }
    let known = |k: &str| COUNTS.contains(&k) || TEXTS.contains(&k) || groups.iter().any(|g| g.contains(&k));
    let keys: std::collections::BTreeSet<&String> = base.keys().chain(mine.keys()).chain(theirs.keys()).filter(|k| !known(k)).collect();
    for k in keys {
        let (b, m, t) = (get(base, k), get(mine, k), get(theirs, k));
        put(k, match k.as_str() {
            "boundElements" => lists(b, m, t),
            "customData" => match (m, t) {
                (Some(Value::Object(m)), Some(Value::Object(t))) => Some(Value::Object(each(b.as_ref().and_then(Value::as_object).unwrap_or(&Map::new()), &m, &t, mine_first))),
                (m, t) => one(b, m, t, mine_first),
            },
            _ => one(b, m, t, mine_first),
        });
    }
    out
}

fn one(base: Option<Value>, mine: Option<Value>, theirs: Option<Value>, mine_first: bool) -> Option<Value> {
    if mine == base || theirs != base && !mine_first { theirs } else { mine }
}

fn each(base: &Fields, mine: &Fields, theirs: &Fields, mine_first: bool) -> Fields {
    let keys: std::collections::BTreeSet<&String> = mine.keys().chain(theirs.keys()).collect();
    keys.into_iter().filter_map(|k| Some((k.clone(), one(base.get(k).cloned(), mine.get(k).cloned(), theirs.get(k).cloned(), mine_first)?))).collect()
}

/// What's attached to something: what either of them added is there, and what either took away isn't.
fn lists(base: Option<Value>, mine: Option<Value>, theirs: Option<Value>) -> Option<Value> {
    let list = |v: Option<Value>| match v {
        Some(Value::Array(l)) => l,
        _ => vec![],
    };
    let (b, m, t) = (list(base), list(mine), list(theirs));
    let id = |v: &Value| v["id"].as_str().map(str::to_string);
    let ids = |l: &[Value]| l.iter().filter_map(id).collect::<std::collections::HashSet<_>>();
    let (was, here, there) = (ids(&b), ids(&m), ids(&t));
    let mut out: Vec<Value> = t.into_iter().filter(|v| id(v).is_some_and(|i| here.contains(&i) || !was.contains(&i))).collect();
    out.extend(m.into_iter().filter(|v| id(v).is_some_and(|i| !there.contains(&i) && !was.contains(&i))));
    (!out.is_empty()).then(|| out.into())
}

// ------------------------------------------------------------------- texts

/// Words, and what's between them.
fn words(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut from = 0;
    let mut before = None;
    for (i, c) in s.char_indices() {
        // each line break and sign by itself, as lines are often alike
        let kind = if c.is_alphanumeric() { 0 } else if c == ' ' { 1 } else { 2 };
        if before.is_some_and(|b| b != kind || kind == 2) {
            out.push(&s[from..i]);
            from = i;
        }
        before = Some(kind);
    }
    if from < s.len() {
        out.push(&s[from..]);
    }
    out
}

/// Which words of `a` are still in `b`, and where.
fn kept(a: &[&str], b: &[&str]) -> Vec<Option<usize>> {
    let start = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(x, y)| x == y).count();
    let mut out: Vec<Option<usize>> = (0..a.len()).map(|i| (i < start).then_some(i).or_else(|| (i >= a.len() - end).then(|| b.len() - (a.len() - i)))).collect();
    let (x, y) = (&a[start..a.len() - end], &b[start..b.len() - end]);
    if x.is_empty() || y.is_empty() {
        return out;
    }
    // how many they have in common from each place on
    let w = y.len() + 1;
    let mut n = vec![0u16; (x.len() + 1) * w];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            n[i * w + j] = if x[i] == y[j] { n[(i + 1) * w + j + 1] + 1 } else { n[(i + 1) * w + j].max(n[i * w + j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < x.len() && j < y.len() {
        if x[i] == y[j] {
            out[start + i] = Some(start + j);
            (i, j) = (i + 1, j + 1);
        } else if n[(i + 1) * w + j] >= n[i * w + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// A text that two people changed at once: what either took away is gone, and what both wrote is there. At the same place `first` comes first.
pub fn texts(base: &str, first: &str, second: &str) -> String {
    if first == second || second == base {
        return first.into();
    }
    if first == base {
        return second.into();
    }
    let (b, x, y) = (words(base), words(first), words(second));
    if b.len().max(x.len()).max(y.len()) > MOST_WORDS {
        return format!("{first}\n{second}");
    }
    let (in_x, in_y) = (kept(&b, &x), kept(&b, &y));
    let mut out = String::new();
    // two words that were never beside each other don't become one
    let mut put = |s: &str| {
        if out.ends_with(char::is_alphanumeric) && s.starts_with(char::is_alphanumeric) {
            out.push(' ');
        }
        out += s;
    };
    let (mut i, mut j) = (0, 0);
    for k in 0..=b.len() {
        // what was written before this word
        let (to_i, to_j) = match k < b.len() {
            true => (in_x[k].unwrap_or(i), in_y[k].unwrap_or(j)),
            false => (x.len(), y.len()),
        };
        let (one, two) = (x[i..to_i].concat(), y[j..to_j].concat());
        put(&one);
        if one != two {
            put(&two);
        }
        (i, j) = (to_i, to_j);
        if k < b.len() {
            let (here, there) = (in_x[k].is_some(), in_y[k].is_some());
            if here && there {
                put(b[k]);
            }
            (i, j) = (i + usize::from(here), j + usize::from(there));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Kind;

    fn el(f: impl FnOnce(&mut Element)) -> Arc<Element> {
        let mut e = Element { id: "e".into(), width: 100.0, height: 50.0, ..Default::default() };
        f(&mut e);
        Arc::new(e)
    }

    fn from(b: &Arc<Element>, f: impl FnOnce(&mut Element)) -> Arc<Element> {
        let mut e = (**b).clone();
        f(&mut e);
        e.touch();
        Arc::new(e)
    }

    #[test]
    fn words_of_both_stay() {
        assert_eq!(texts("Hello", "Hello world", "Hello there"), "Hello world there");
        assert_eq!(texts("one two three", "one 2 three", "one two three four"), "one 2 three four");
        assert_eq!(texts("Red", "Green", "Blue"), "Green Blue");
        assert_eq!(texts("a b c", "a c", "a b c d"), "a c d");
        assert_eq!(texts("", "Ann", "Ben"), "Ann Ben");
        assert_eq!(texts("x", "x", "y"), "y");
        assert_eq!(texts("same", "other", "other"), "other");
        assert_eq!(texts("first\nsecond", "first\nAnn's\nsecond", "first\nsecond\nBen's"), "first\nAnn's\nsecond\nBen's");
        // long ones aren't compared word by word
        let long = "word ".repeat(4000);
        let both = texts(&long, &format!("{long}Ann"), &format!("{long}Ben"));
        assert!(both.contains("Ann") && both.contains("Ben"));
    }

    /// Whatever they do, each word that somebody added is there.
    #[test]
    fn nothing_typed_is_lost_at_random() {
        for _ in 0..3000 {
            let base: Vec<String> = (0..rand::random_range(0..12)).map(|_| format!("w{}", rand::random_range(0..5))).collect();
            let change = |who: &str| {
                let (mut l, mut new) = (base.clone(), vec![]);
                for n in 0..rand::random_range(0..4) {
                    if !l.is_empty() && rand::random_bool(0.4) {
                        l.remove(rand::random_range(0..l.len()));
                    } else {
                        new.push(format!("{who}{n}"));
                        l.insert(rand::random_range(0..=l.len()), format!("{who}{n}"));
                    }
                }
                // one of the new ones can have been taken out again
                new.retain(|w| l.contains(w));
                (l.join(" "), new)
            };
            let ((a, x), (b, y)) = (change("ann"), change("ben"));
            let base = base.join(" ");
            let both = texts(&base, &a, &b);
            let there: Vec<&str> = words(&both);
            assert!(x.iter().chain(&y).all(|w| there.contains(&w.as_str())), "{base:?} {a:?} {b:?} {both:?}");
        }
    }

    #[test]
    fn what_only_one_changed_is_as_that_one_has_it() {
        let b = el(|e| e.stroke_color = "#111111".into());
        let mine = from(&b, |e| (e.x, e.y) = (40.0, 0.0));
        let theirs = from(&b, |e| (e.stroke_color, e.width) = ("#222222".into(), 300.0));
        for (m, t) in [(&mine, &theirs), (&theirs, &mine)] {
            let e = joined(Some(&b), Some(m), Some(t)).unwrap();
            assert_eq!((e.x, e.width, e.stroke_color.as_str()), (40.0, 300.0, "#222222"));
            assert!(e.version > m.version.max(t.version));
        }
        // the same field: whichever counts more, whoever puts it together
        let theirs = from(&b, |e| e.x = -7.0);
        let want = if counts_more(&mine, &theirs) { 40.0 } else { -7.0 };
        assert_eq!(joined(Some(&b), Some(&mine), Some(&theirs)).unwrap().x, want);
        assert_eq!(joined(Some(&b), Some(&theirs), Some(&mine)).unwrap().x, want);
        // both attached an arrow
        let (mut one, mut two) = ((*b).clone(), (*b).clone());
        one.add_bound("p", "arrow");
        two.add_bound("q", "arrow");
        let e = joined(Some(&b), Some(&Arc::new(one)), Some(&Arc::new(two))).unwrap();
        let mut ids: Vec<_> = e.bound_elements.iter().flatten().map(|b| b.id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["p", "q"]);
    }

    #[test]
    fn whats_written_isnt_deleted_by_somebody_else() {
        let b = el(|e| (e.kind, e.text, e.original_text) = (Kind::Text, Some("Plan".into()), Some("Plan".into())));
        let moved = from(&b, |e| e.x = 9.0);
        let wrote = from(&b, |e| (e.text, e.original_text) = (Some("Plan B".into()), Some("Plan B".into())));
        assert!(joined(Some(&b), None, Some(&moved)).is_none() && joined(Some(&b), Some(&moved), None).is_none());
        assert_eq!(joined(Some(&b), None, Some(&wrote)).unwrap().source_text(), "Plan B");
        assert_eq!(joined(Some(&b), Some(&wrote), None).unwrap().source_text(), "Plan B");
        // one was moved while the other was written in
        let e = joined(Some(&b), Some(&wrote), Some(&moved)).unwrap();
        assert_eq!((e.source_text(), e.x), ("Plan B", 9.0));
    }
}
