//! Collections of rules to begin with. They're taken over as a whole or one by one, and are the landscape's own from then on.

use super::{Counted, LineNeed, Need, Rule, What, Which};
use crate::architecture::findings::Severity::{self, High, Low, Medium};
use crate::architecture::radar::Ring;
use crate::architecture::{Id, ObjectKind, Subtype};

/// One of a collection.
pub struct Ready {
    pub key: &'static str,
    pub name: &'static str,
    pub why: &'static str,
    pub severity: Severity,
    pub what: fn() -> What,
}

pub struct Set {
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub rules: &'static [Ready],
}

fn kinds(l: &[ObjectKind]) -> Which {
    Which { kinds: l.to_vec(), ..Default::default() }
}

fn own(l: &[ObjectKind]) -> Which {
    Which { external: Some(false), ..kinds(l) }
}

fn data() -> Which {
    Which { subtypes: vec![Subtype::Database, Subtype::Cache, Subtype::Search], ..own(&[ObjectKind::Store]) }
}

fn never(files: &str, like: &str) -> What {
    What::Text { files: files.into(), never: like.into(), always: String::new() }
}

fn imports(files: &str, paths: &str) -> What {
    What::Imports { files: files.into(), paths: paths.into(), modules: vec![], only: false }
}

const CODE: &str = "*.{rs,go,py,js,jsx,ts,tsx,java,kt,cs,rb,php,c,cc,cpp,h,swift,dart,scala}";

pub const SETS: [Set; 5] = [
    Set {
        key: "basics",
        name: "The basics",
        about: "What somebody who's new here asks first: what's this, who looks after it, and what's it made with.",
        rules: &[
            Ready { key: "owner", name: "Everything of our own has an owner", severity: High, why: "If it breaks at night, somebody has to know whom to call.", what: || What::Has { of: own(&[ObjectKind::System, ObjectKind::App, ObjectKind::Store]), needs: vec![Need::Owner] } },
            Ready { key: "description", name: "Systems and apps say what they're for", severity: Medium, why: "A name alone means something only to those who were there when it was given.", what: || What::Has { of: own(&[ObjectKind::System, ObjectKind::App]), needs: vec![Need::Description] } },
            Ready { key: "technology", name: "Apps and stores say what they're made with", severity: Medium, why: "Without it nobody can tell what has to be updated once there's a hole in something.", what: || What::Has { of: own(&[ObjectKind::App, ObjectKind::Store]), needs: vec![Need::Technology] } },
            Ready { key: "lines", name: "Connections have a name", severity: Low, why: "That two things are connected can be seen. What for can't.", what: || What::LinesHave { from: Which::default(), to: Which::default(), needs: vec![LineNeed::Name] } },
            Ready { key: "names", name: "No names that are only for now", severity: Low, why: "What's called new, old or temporary is called that for years.", what: || What::Names { of: Which::default(), like: r"(?i)\b(new|old|temp|tmp|test2?|misc|copy|untitled)\b".into(), not: true } },
        ],
    },
    Set {
        key: "boundaries",
        name: "Systems that stay apart",
        about: "So that each system can be changed, released and repaired without the others.",
        rules: &[
            Ready { key: "rings", name: "Systems don't need each other in a ring", severity: High, why: "In a ring none of them can be changed or started without all others.", what: || What::NoRings { of: kinds(&[ObjectKind::System]) } },
            Ready { key: "stores", name: "Each database is used by one system", severity: High, why: "What several systems read and write can only be changed by all of them at once. Ask the system that it's of instead.", what: || What::Shared { of: data(), most: 1 } },
            Ready { key: "outside", name: "Nothing external gets at our databases", severity: High, why: "Whoever does would see all of it, and would have to be asked before anything in it changes.", what: || What::Uses { from: Which { external: Some(true), kinds: vec![ObjectKind::System, ObjectKind::App], ..Default::default() }, to: data(), only: false, relations: vec![] } },
            Ready { key: "people", name: "People don't work in databases", severity: Medium, why: "What's changed by hand is in no history and passes no check.", what: || What::Uses { from: kinds(&[ObjectKind::Actor]), to: data(), only: false, relations: vec![] } },
            Ready { key: "size", name: "A system has at most 15 apps and stores", severity: Low, why: "More than that isn't one thing any more, and no team knows all of it.", what: || What::AtMost { of: kinds(&[ObjectKind::System]), what: Counted::Parts, most: 15 } },
        ],
    },
    Set {
        key: "choices",
        name: "What we build with",
        about: "Goes by what was decided on the radar.",
        rules: &[
            Ready { key: "hold", name: "Nothing is made with what's on hold", severity: High, why: "It was decided against. Take what's on the radar for it, or decide anew there.", what: || What::MadeWith { of: own(&[]), rings: vec![Ring::Hold], technologies: vec![], only: false } },
            Ready { key: "assess", name: "Nothing live is made with what's only looked at", severity: Medium, why: "It should be tried where it does little harm first.", what: || What::MadeWith { of: own(&[ObjectKind::System, ObjectKind::App, ObjectKind::Store]), rings: vec![Ring::Assess], technologies: vec![], only: false } },
            Ready { key: "place", name: "Apps say where their code is", severity: Low, why: "So that the model can be held against the code, and a file leads to whoever knows about it.", what: || What::Has { of: own(&[ObjectKind::App]), needs: vec![Need::Place] } },
            Ready { key: "lines", name: "Connections between systems say how", severity: Low, why: "Whoever is to open a firewall or to look for a slow call needs to know it.", what: || What::LinesHave { from: kinds(&[ObjectKind::System]), to: kinds(&[ObjectKind::System]), needs: vec![LineNeed::Technology] } },
        ],
    },
    Set {
        key: "safe-code",
        name: "Nothing in the code that has no place there",
        about: "Found by words in files. It doesn't take the place of a program that looks for holes.",
        rules: &[
            Ready { key: "keys", name: "No private keys", severity: High, why: "Whoever can read the code has it then, for ever. Take it out, and make a new one.", what: || never("", r"-----BEGIN ([A-Z]+ )?PRIVATE KEY-----") },
            Ready { key: "secrets", name: "No passwords and tokens in programs", severity: High, why: "They belong into the environment or a store for secrets.", what: || never(CODE, r#"(?i)\b(password|passwd|secret|api_?key|access_?token)\b\s*[:=]\s*["'][^"'\s$\{<]{12,}["']"#) },
            Ready { key: "checks", name: "Certificates are always checked", severity: High, why: "Without it anybody in between can read and change what's sent.", what: || never(CODE, r"(?i)(rejectUnauthorized\s*:\s*false|InsecureSkipVerify\s*:\s*true|verify\s*=\s*False|danger_accept_invalid_certs\(\s*true|CURLOPT_SSL_VERIFYPEER\s*,\s*(0|false))") },
            Ready { key: "conflicts", name: "No leftovers of a merge", severity: Medium, why: "Two versions of the same lines are both still there.", what: || never("", r"^(<{7}|>{7}) \S") },
            Ready { key: "debuggers", name: "No breakpoints", severity: Low, why: "They stop the program where nobody looks.", what: || never("*.{js,jsx,ts,tsx,py,rb,php}", r"^\s*(debugger;?|breakpoint\(\)|import pdb.*|binding\.pry|dd\(.*\);)\s*$") },
        ],
    },
    Set {
        key: "layers",
        name: "Layers in the code",
        about: "The folders are the ones that many have. Change them to yours.",
        rules: &[
            Ready { key: "domain", name: "What it's about knows nothing of the web and of the database", severity: High, why: "So that the rules of the business can be read and tested without either.", what: || imports("**/{domain,core}/**", "**/{web,http,api,controllers,db,database,persistence,infrastructure}/**") },
            Ready { key: "pages", name: "Pages don't get at the database", severity: High, why: "They ask what's in between, which is where rights are looked at.", what: || imports("**/{ui,pages,views,components}/**", "**/{db,database,persistence,repositories}/**") },
            Ready { key: "tests", name: "Programs don't use what's for tests", severity: Medium, why: "It'd be released along with it, and with less care than the rest.", what: || imports("**/{src,app,lib,internal}/**", "**/{test,tests,__tests__,fixtures,mocks}/**") },
            Ready { key: "names", name: "Names of files have no spaces", severity: Low, why: "Some tool will always take them for two.", what: || What::FileNames { files: CODE.into(), like: r"\s".into(), not: true } },
        ],
    },
];

/// All rules of a collection, or one of them. `there` are those that the landscape has already, which aren't given again.
pub fn from_set<'a>(set: &str, one: Option<&str>, there: impl Iterator<Item = &'a Rule>, new_id: &mut dyn FnMut() -> Id) -> Vec<(Id, Rule)> {
    let (mut had, mut last) = (vec![], 0.0f64);
    for r in there {
        had.push(r.from.clone());
        last = last.max(r.order);
    }
    let Some(s) = SETS.iter().find(|s| s.key == set) else { return vec![] };
    let all = s.rules.iter().filter(|r| one.is_none_or(|o| o == r.key)).map(|r| (r, format!("{set}/{}", r.key))).filter(|(_, from)| !had.contains(from));
    all.enumerate().map(|(i, (r, from))| {
        let mut n = Rule::new(r.name, r.severity, (r.what)());
        (n.why, n.from, n.order) = (r.why.into(), from, last + 1.0 + i as f64);
        (new_id(), n)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::architecture::Project;
    use std::collections::HashSet;

    #[test]
    fn all_that_is_ready_can_be_told() {
        let m = Project::empty("L", "D").model;
        let mut n = 0;
        let mut seen = HashSet::new();
        for s in &SETS {
            let all = from_set(s.key, None, std::iter::empty(), &mut || { n += 1; n.to_string() });
            assert_eq!(all.len(), s.rules.len());
            assert!((4..=6).contains(&all.len()), "{}", s.key);
            for (_, r) in &all {
                assert_eq!(r.trouble(&m), None, "{}", r.name);
                assert!(!r.why.is_empty() && seen.insert(r.name.clone()), "{}", r.name);
                // and it's the same once it was in a file
                let v = serde_json::to_value(r).unwrap();
                assert_eq!(serde_json::from_value::<Rule>(v).unwrap(), *r, "{}", r.name);
            }
            assert!(from_set(s.key, None, all.iter().map(|r| &r.1), &mut String::new).is_empty());
        }
    }
}
