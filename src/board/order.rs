//! What's above what on a board. Each element has a word for it, its `index`, as in the web app: sorted by these, elements are in the order that
//! they're drawn in. So moving one changes only that one, whatever others put in between at the same time.
//!
//! A word has a whole number in front, which says by its first letter how long it is, and digits after it. There's always room for another one
//! between two, before the first and after the last, and adding many at the end keeps them short.

use crate::model::Element;
use std::sync::Arc;

const DIGITS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
/// What came from elsewhere and is longer than this isn't one.
const LONGEST: usize = 120;
const KEY: &str = "index";

fn digit(b: u8) -> Option<usize> {
    DIGITS.iter().position(|d| *d == b)
}

/// How long the whole number is that begins with this letter.
fn length(first: u8) -> Option<usize> {
    match first {
        b'a'..=b'z' => Some((first - b'a') as usize + 2),
        b'A'..=b'Z' => Some((b'Z' - first) as usize + 2),
        _ => None,
    }
}

fn split(w: &str) -> Option<(&[u8], &[u8])> {
    let b = w.as_bytes();
    let n = length(*b.first()?)?;
    (b.len() >= n && b.len() <= LONGEST && b[1..].iter().all(|d| digit(*d).is_some())).then(|| b.split_at(n))
}

pub fn is_word(w: &str) -> bool {
    // with zeros at the end there would be nothing between it and the one without
    split(w).is_some_and(|(_, rest)| rest.last() != Some(&b'0'))
}

/// The next whole number, or the one before. Nothing at the very end of them, which nobody gets to.
fn step(whole: &[u8], up: bool) -> Option<Vec<u8>> {
    let mut w = whole.to_vec();
    for i in (1..w.len()).rev() {
        let d = digit(w[i])?;
        if up && d < 61 || !up && d > 0 {
            w[i] = DIGITS[if up { d + 1 } else { d - 1 }];
            return Some(w);
        }
        w[i] = DIGITS[if up { 0 } else { 61 }];
    }
    let first = match (w[0], up) {
        (b'Z', true) => b'a',
        (b'a', false) => b'Z',
        (b'z', true) | (b'A', false) => return None,
        (c, true) => c + 1,
        (c, false) => c - 1,
    };
    Some(std::iter::once(first).chain(std::iter::repeat_n(DIGITS[if up { 0 } else { 61 }], length(first)? - 1)).collect())
}

/// Digits that are between two others, each as if it had zeros without end after it. `b` is nothing for what's above all.
fn middle(a: &[u8], b: Option<&[u8]>) -> Vec<u8> {
    let at = |s: &[u8], i: usize| s.get(i).and_then(|d| digit(*d)).unwrap_or(0);
    let mut out = vec![];
    let mut above = b;
    for i in 0.. {
        let (x, y) = (at(a, i), above.map_or(62, |b| at(b, i)));
        if x == y {
            out.push(DIGITS[x]);
            continue;
        }
        if y - x > 1 {
            out.push(DIGITS[(x + y) / 2]);
            return out;
        }
        out.push(DIGITS[x]);
        // it's below the other one from here on, whatever follows
        above = None;
    }
    out
}

/// A word between two others. Nothing if there's none, as they aren't in that order.
pub fn between(a: Option<&str>, b: Option<&str>) -> Option<String> {
    if a.zip(b).is_some_and(|(a, b)| a >= b) {
        return None;
    }
    let made = match (a, b) {
        (None, None) => b"a0".to_vec(),
        (Some(a), None) => {
            let (whole, rest) = split(a)?;
            step(whole, true).unwrap_or_else(|| [whole, &middle(rest, None)].concat())
        }
        (None, Some(b)) => {
            let (whole, rest) = split(b)?;
            if rest.is_empty() { step(whole, false)? } else { whole.to_vec() }
        }
        (Some(a), Some(b)) => {
            let ((x, r), (y, s)) = (split(a)?, split(b)?);
            if x == y {
                [x, &middle(r, Some(s))].concat()
            } else {
                match step(x, true) {
                    Some(n) if n.as_slice() < b.as_bytes() => n,
                    _ => [x, &middle(r, None)].concat(),
                }
            }
        }
    };
    String::from_utf8(made).ok().filter(|w| w.len() <= LONGEST)
}

/// So many of them between two others, in order and each as short as it can be.
fn many(a: Option<&str>, b: Option<&str>, n: usize) -> Option<Vec<String>> {
    if n == 0 {
        return Some(vec![]);
    }
    if b.is_none() {
        let mut out: Vec<String> = vec![];
        for _ in 0..n {
            let w = between(out.last().map(String::as_str).or(a), None)?;
            out.push(w);
        }
        return Some(out);
    }
    let w = between(a, b)?;
    let mut out = many(a, Some(&w), n / 2)?;
    let after = many(Some(&w), b, n - n / 2 - 1)?;
    out.push(w);
    out.extend(after);
    Some(out)
}

pub fn index(e: &Element) -> Option<&str> {
    e.extra.get(KEY)?.as_str().filter(|w| is_word(w))
}

pub fn set_index(e: &mut Element, w: &str) {
    e.extra.insert(KEY.into(), w.into());
}

/// Two can have the same word, if it was made for both at once. Then it's by their ids, for everybody alike.
fn place(e: &Element) -> (&str, &str) {
    (index(e).unwrap_or(""), &e.id)
}

/// Puts elements in the order that their words say.
pub fn sort(all: &mut [Arc<Element>]) {
    if !all.is_sorted_by(|a, b| place(a) <= place(b)) {
        all.sort_by(|a, b| place(a).cmp(&place(b)));
    }
}

/// Has the words say what the order is. Only those that don't fit get another one, as few as can be. Gives whether there were any.
pub fn mend(all: &mut [Arc<Element>]) -> bool {
    if all.iter().all(|e| index(e).is_some()) && all.is_sorted_by(|a, b| place(a) < place(b)) {
        return false;
    }
    let keep = staying(all);
    let mut from = 0;
    while from < all.len() {
        if keep[from] {
            from += 1;
            continue;
        }
        let mut to = from;
        while to < all.len() && !keep[to] {
            to += 1;
        }
        let word = |i: usize| index(&all[i]).map(str::to_string);
        let before = from.checked_sub(1).and_then(word);
        // those right after it with the same word leave no room, so they get others as well
        while to < all.len() && word(to) <= before && before.is_some() {
            to += 1;
        }
        let after = (to < all.len()).then(|| word(to)).flatten();
        let Some(new) = many(before.as_deref(), after.as_deref(), to - from) else {
            // somebody had them grow without end, so all of them begin anew
            let new = many(None, None, all.len()).unwrap_or_default();
            all.iter_mut().zip(new).for_each(|(e, w)| give(e, &w));
            return true;
        };
        all[from..to].iter_mut().zip(new).for_each(|(e, w)| give(e, &w));
        from = to;
    }
    true
}

fn give(e: &mut Arc<Element>, w: &str) {
    if index(e) != Some(w) {
        let e = Arc::make_mut(e);
        set_index(e, w);
        e.touch();
    }
}

/// Which ones can stay as they are: the longest row of them whose words are in order already.
fn staying(all: &[Arc<Element>]) -> Vec<bool> {
    // the last one of the best row of each length, and what comes before each
    let (mut last, mut before): (Vec<usize>, Vec<Option<usize>>) = (vec![], vec![None; all.len()]);
    for (i, e) in all.iter().enumerate().filter(|(_, e)| index(e).is_some()) {
        let at = last.partition_point(|j| place(&all[*j]) < place(e));
        before[i] = at.checked_sub(1).map(|k| last[k]);
        if at == last.len() { last.push(i) } else { last[at] = i }
    }
    let mut keep = vec![false; all.len()];
    let mut i = last.last().copied();
    while let Some(k) = i {
        keep[k] = true;
        i = before[k];
    }
    keep
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(ids: &[&str]) -> Vec<Arc<Element>> {
        ids.iter().map(|i| Arc::new(Element { id: (*i).into(), ..Default::default() })).collect()
    }

    #[test]
    fn theres_always_room() {
        let mut all: Vec<String> = vec![between(None, None).unwrap()];
        // at the end, at the beginning, and again and again at the same place
        for _ in 0..3000 {
            all.push(between(all.last().map(String::as_str), None).unwrap());
        }
        assert!(all.iter().all(|w| w.len() <= 4), "they stay short");
        for _ in 0..3000 {
            all.insert(0, between(None, Some(&all[0])).unwrap());
        }
        for _ in 0..200 {
            let w = between(Some(&all[2000]), Some(&all[2001])).unwrap();
            all.insert(2001, w);
        }
        assert!(all.is_sorted_by(|a, b| a < b) && all.iter().all(|w| is_word(w)));
        for odd in ["", "a", "b0", "a00", "a0-", "é0", "a10"] {
            assert!(!is_word(odd), "{odd}");
        }
        assert_eq!(between(Some("a1"), Some("a1")), None);
        assert_eq!(between(Some("a2"), Some("a1")), None);
    }

    #[test]
    fn at_random_its_always_between() {
        let mut all = vec!["a0".to_string()];
        for _ in 0..4000 {
            let i = rand::random_range(0..=all.len());
            let w = between(i.checked_sub(1).map(|j| all[j].as_str()), all.get(i).map(String::as_str)).unwrap();
            all.insert(i, w);
        }
        assert!(all.is_sorted_by(|a, b| a < b) && all.iter().all(|w| is_word(w)));
    }

    #[test]
    fn only_what_moved_gets_another_word() {
        let mut all = named(&["a", "b", "c", "d", "e", "f"]);
        assert!(mend(&mut all) && !mend(&mut all));
        let before = all.clone();
        let c = all.remove(2);
        all.push(c);
        assert!(mend(&mut all));
        let changed: Vec<&str> = all.iter().filter(|e| !before.iter().any(|b| Arc::ptr_eq(b, e))).map(|e| e.id.as_str()).collect();
        assert_eq!(changed, ["c"]);
        let order: Vec<String> = all.iter().map(|e| e.id.clone()).collect();
        sort(&mut all);
        assert_eq!(all.iter().map(|e| e.id.clone()).collect::<Vec<_>>(), order);
        // two that were put at the same place at once, and then something between them
        let mut all = named(&["a", "b", "x", "c"]);
        for (i, w) in [(0, "a0"), (1, "a1"), (3, "a1")] {
            set_index(Arc::make_mut(&mut all[i]), w);
        }
        assert!(mend(&mut all));
        assert!(all.is_sorted_by(|a, b| place(a) < place(b)), "{all:?}");
        // whatever a file has in it
        let mut all = named(&["a", "b"]);
        set_index(Arc::make_mut(&mut all[0]), &"z".repeat(3000));
        assert!(mend(&mut all) && all.iter().all(|e| index(e).is_some()));
    }
}
