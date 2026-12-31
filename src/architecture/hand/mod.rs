//! The whole model as YAML that people write by hand: names in place of ids, what's in something below it, and nothing that can be told
//! from the rest. It can be in several files. `docs/architecture/code.md` says all that can be in one.
//!
//! Something is found again by its name and what it's in, or by an `id` beside it, so that it can get another name. What isn't said stays as
//! it is, and what's no longer there is only taken out if that's asked for.

mod names;
mod node;
mod read;
mod text;
mod write;

pub use names::Found;
pub use read::{Gone, Source, read};
pub use text::Y;
pub use write::{AllNames, Ways, Written, write};

/// All things of a model by their names, to find what somebody means.
pub fn names_of(m: &super::Model) -> AllNames {
    AllNames::new(m)
}

use std::collections::BTreeMap;

/// What a file begins with, and the newest version of it.
pub const KEY: &str = "excalipanel";
pub const VERSION: u64 = 1;
/// What can be in a file, as a JSON Schema for editors.
pub const SCHEMA: &str = include_str!("../../../docs/architecture/by-hand-1.json");
/// How many files one can have beside it, and how large all of them can be together.
pub const MOST_FILES: usize = 200;
pub const MOST_IN_ALL: usize = 16 << 20;

/// Files by their paths, which begin in one folder. Nothing outside of that can be asked for.
pub trait Shelf {
    fn text(&self, path: &str) -> Result<String, String>;
    /// All paths there are, for those that are named by a pattern.
    fn names(&self) -> Vec<String>;
}

impl Shelf for BTreeMap<String, String> {
    fn text(&self, path: &str) -> Result<String, String> {
        self.get(path).cloned().ok_or_else(|| "there's no such file".into())
    }

    fn names(&self) -> Vec<String> {
        self.keys().cloned().collect()
    }
}

/// A text without anything beside it.
pub fn alone(name: &str, text: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(name.to_string(), text.to_string())])
}

/// Whether a text is a model that was written by hand, by how it begins. The whole of it isn't looked at.
pub fn is_by_hand(text: &str) -> bool {
    let text = text.trim_start_matches('\u{feff}').trim_start();
    if text.starts_with('{') {
        return text.len() <= super::MOST_BYTES && serde_json::from_str::<serde_json::Value>(text).is_ok_and(|v| v.get(KEY).is_some_and(|v| !v.is_string()));
    }
    let own = |l: &str| l.trim_start_matches(['"', '\'']).strip_prefix(KEY).is_some_and(|r| r.trim_start_matches(['"', '\'']).trim_start().starts_with(':'));
    text.lines().take(5000).any(own)
}

/// A path beside another file, in the same folder or from there on. Nothing if it leads out of all of it.
pub(super) fn beside(file: &str, path: &str) -> Option<String> {
    let path = path.trim().replace('\\', "/");
    if path.is_empty() || path.starts_with('/') || path.contains(':') || path.chars().any(char::is_control) {
        return None;
    }
    let mut out: Vec<&str> = file.rsplit_once('/').map_or(vec![], |f| f.0.split('/').collect());
    for p in path.split('/') {
        match p {
            "" | "." => {}
            ".." => drop(out.pop()?),
            p => out.push(p),
        }
    }
    Some(out.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_told_by_how_it_begins() {
        assert!(is_by_hand("# ours\nexcalipanel: 1\nname: Shop\n"));
        assert!(is_by_hand("name: Shop\n\"excalipanel\": 1\n"));
        assert!(is_by_hand("{ \"excalipanel\": 1 }"));
        for other in ["format: excalipanel-model\nversion: 1\n", "{ \"type\": \"excalipanel\", \"schema\": 1 }", "a:\n  excalipanel: 1\n", "excalipanel-model: 1", ""] {
            assert!(!is_by_hand(other), "{other}");
        }
    }

    #[test]
    fn files_beside_stay_in_the_folder() {
        assert_eq!(beside("a/b.yaml", "../c/d.yaml").as_deref(), Some("c/d.yaml"));
        assert_eq!(beside("b.yaml", "./x/*.yaml").as_deref(), Some("x/*.yaml"));
        for bad in ["../x", "/etc/passwd", "C:\\x", "", "https://example.com/x"] {
            assert_eq!(beside("b.yaml", bad), None, "{bad}");
        }
    }
}
