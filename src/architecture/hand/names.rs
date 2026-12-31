//! Names in place of ids. `API` is enough if there's only one, `Shop/API` tells it from others, and `#…` is the id if nothing else does.

use crate::architecture::{Id, plain_name};
use std::collections::HashMap;

/// So many parts at the end of a path are looked up at once. The rest is compared.
const PARTS: usize = 6;
/// So many of the same name are told of.
const TOLD: usize = 6;

/// What became of looking for a name.
#[derive(Debug, PartialEq)]
pub enum Found {
    One(Id),
    None,
    /// All that could be meant, as they'd have to be written.
    Several(Vec<String>),
}

/// Some things by their names, each with all that it's in.
#[derive(Default)]
pub struct Names {
    ids: Vec<Id>,
    /// As they're compared, and as they're written.
    full: Vec<String>,
    shown: Vec<Vec<String>>,
    ends: HashMap<String, Vec<usize>>,
    whole: HashMap<String, Vec<usize>>,
    number: HashMap<Id, usize>,
    /// By what else they're called: ids of the model and of other files.
    called: HashMap<String, Id>,
}

/// A path as it's compared. A name can have a `/` in it as well, which makes no difference.
fn canon(s: &str) -> String {
    s.split('/').map(plain_name).collect::<Vec<_>>().join("/")
}

impl Names {
    /// Adds something, with the names of what it's in from the outermost on, and its own at the end.
    pub fn add(&mut self, id: &str, path: Vec<String>) {
        let n = self.ids.len();
        let full = canon(&path.join("/"));
        let starts: Vec<usize> = std::iter::once(0).chain(full.match_indices('/').map(|(i, _)| i + 1)).collect();
        for s in starts.iter().rev().take(PARTS) {
            self.ends.entry(full[*s..].into()).or_default().push(n);
        }
        self.whole.entry(full.clone()).or_default().push(n);
        self.number.insert(id.into(), n);
        self.called.entry(id.into()).or_insert_with(|| id.into());
        self.ids.push(id.into());
        self.full.push(full);
        self.shown.push(path);
    }

    pub fn has(&self, id: &str) -> bool {
        self.number.contains_key(id)
    }

    /// Another word for one of them, that comes after a `#`.
    pub fn call(&mut self, id: &str, also: &str) {
        self.called.entry(also.into()).or_insert_with(|| id.into());
    }

    /// Looks for a name. What's nearest to `near` goes first: in it, beside it, beside what it's in, and so on.
    pub fn find(&self, s: &str, near: Option<&str>) -> Found {
        let s = s.trim();
        if let Some(id) = s.strip_prefix('#').and_then(|i| self.called.get(i)) {
            return Found::One(id.clone());
        }
        let asked = canon(s);
        if asked.is_empty() {
            return Found::None;
        }
        if let Some(n) = near.and_then(|n| self.number.get(n)) {
            let mut around = self.full[*n].as_str();
            loop {
                if let Some([one]) = self.whole.get(&format!("{around}/{asked}")).map(Vec::as_slice) {
                    return Found::One(self.ids[*one].clone());
                }
                let Some((up, _)) = around.rsplit_once('/') else { break };
                around = up;
            }
        }
        let from = asked.match_indices('/').rev().nth(PARTS - 1).map_or(0, |(i, _)| i + 1);
        let fits = |n: &&usize| from == 0 || self.full[**n] == asked || self.full[**n].ends_with(&format!("/{asked}"));
        let all: Vec<&usize> = self.ends.get(&asked[from..]).into_iter().flatten().filter(fits).collect();
        match (&all[..], self.whole.get(&asked).map(Vec::as_slice)) {
            ([], _) => Found::None,
            ([one], _) => Found::One(self.ids[**one].clone()),
            (_, Some([one])) => Found::One(self.ids[*one].clone()),
            (l, _) => {
                let mut l: Vec<String> = l.iter().map(|n| self.shown[**n].join("/")).collect();
                l.sort();
                l.truncate(TOLD);
                Found::Several(l)
            }
        }
    }

    /// The shortest way to write one so that it's found again. The second says whether that's its id.
    pub fn short(&self, id: &str, near: Option<&str>) -> (String, bool) {
        if let Some(path) = self.number.get(id).map(|n| &self.shown[*n]) {
            for from in (0..path.len()).rev() {
                let s = path[from..].join("/");
                // spaces at the ends would be lost on the way
                if s.trim() == s && self.find(&s, near) == Found::One(id.into()) {
                    return (s, false);
                }
            }
        }
        (format!("#{id}"), true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Names {
        let mut n = Names::default();
        for (id, p) in [("1", "Sales/Shop"), ("2", "Sales/Shop/API"), ("3", "Sales/Bank"), ("4", "Sales/Bank/API"), ("5", "Sales/Shop/Web"), ("6", "Other/TCP/IP gate"), ("7", "A/x"), ("8", "a/X")] {
            let mut path: Vec<String> = p.splitn(3, '/').map(Into::into).collect();
            if id == "6" {
                path = vec!["Other".into(), "TCP/IP gate".into()];
            }
            n.add(id, path);
        }
        n
    }

    #[test]
    fn names_are_found_as_short_as_they_can_be() {
        let n = names();
        assert_eq!(n.find("web", None), Found::One("5".into()));
        assert_eq!(n.find(" shop / api ", None), Found::One("2".into()));
        assert!(matches!(n.find("API", None), Found::Several(l) if l == ["Sales/Bank/API", "Sales/Shop/API"]));
        assert_eq!(n.find("API", Some("5")), Found::One("2".into()));
        assert_eq!(n.find("API", Some("3")), Found::One("4".into()));
        assert_eq!(n.find("tcp/ip  gate", None), Found::One("6".into()));
        assert_eq!(n.find("nothing", None), Found::None);
        assert_eq!(n.short("2", None), ("Shop/API".into(), false));
        assert_eq!(n.short("2", Some("5")), ("API".into(), false));
        // nothing but the id tells these apart
        assert_eq!(n.short("8", None), ("#8".into(), true));
        assert_eq!(n.find("#8", None), Found::One("8".into()));
    }
}
