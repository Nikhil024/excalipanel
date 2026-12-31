//! Where something is in the code: a repository, a branch, a folder or a file in it, and a line. Nothing here reads a disk or asks a
//! server. `crate::folder` reads a folder, and gives a [`Tree`] of what's in it.

mod against;
mod glob;
mod imports;
mod tree;

pub use against::*;
pub use glob::{Glob, Ignore, MOST_PATTERN, pattern};
pub use imports::{Finder, Import, Lang, imports, leads_to};
pub use tree::Tree;

use super::{Command, Id, Kind, Link, Model, Object, ObjectKind, plain_name};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// How many places one object can have, and how long a path can be.
pub const MOST_PLACES: usize = 50;
const LONGEST: usize = 1000;
/// How many days have their number kept.
pub const MOST_DAYS: usize = 400;

/// Where something is in the code.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "CodePlace"))]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// One of the repositories of the landscape, by its id.
    pub repository: Id,
    /// Only if it's another one than that of the repository.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub branch: String,
    /// A folder or a file, from the top of the repository on and with `/`. Empty for all of it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    /// Counted from 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

/// A repository that things of the landscape are in. Where it is on somebody's computer isn't said here, ever.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Repository {
    pub name: String,
    /// Where it is on the web, such as `https://github.com/example/shop`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
    /// The branch that places are in if they don't say another one. `main` if it isn't said.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub branch: String,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

/// How much of the model was in the code on a day.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "CodeDay"))]
pub struct Day {
    pub found: u32,
    pub counted: u32,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

impl Day {
    pub fn number(&self) -> Option<u32> {
        number(self.found as usize, self.counted as usize)
    }
}

/// Why something in the code isn't in the model on purpose.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "PassedFolder"))]
pub struct Passed {
    pub reason: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    /// In milliseconds since 1970.
    #[serde(default)]
    pub time: i64,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

/// What a landscape says about the code that it's of.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct CodeNotes {
    /// By their ids.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub repositories: BTreeMap<Id, Repository>,
    /// How much of the model was found, by the day as in 2026-12-31.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub days: BTreeMap<String, Day>,
    /// Folders that aren't in the model on purpose, by the id of the repository, a colon and the path.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub passed: BTreeMap<String, Passed>,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

impl Repository {
    pub fn main(&self) -> &str {
        if self.branch.is_empty() { "main" } else { &self.branch }
    }
}

/// How many of a hundred, rounded down so that it's only 100 if it's all of them. Nothing if there's nothing to count.
pub fn number(found: usize, counted: usize) -> Option<u32> {
    (found * 100).checked_div(counted).map(|n| n as u32)
}

/// A path as it's kept: with `/`, without what means nothing, and never out of the repository. Nothing if it would lead there.
pub fn tidy(path: &str) -> Option<String> {
    let path = path.trim().replace('\\', "/");
    let drive = path.len() > 1 && path.as_bytes()[1] == b':' && path.as_bytes()[0].is_ascii_alphabetic();
    if path.len() > LONGEST || drive || path.starts_with('~') || path.chars().any(char::is_control) {
        return None;
    }
    let mut out: Vec<&str> = vec![];
    for p in path.split('/') {
        match p {
            "" | "." => {}
            ".." => return None,
            p => out.push(p),
        }
    }
    Some(out.join("/"))
}

/// A place as somebody types it, `src/api` or `src/api/main.rs:12`: the path and the line.
pub fn typed(s: &str) -> Option<(String, Option<u32>)> {
    let s = s.trim();
    let (path, line) = match s.rsplit_once(':') {
        Some((p, l)) if !l.is_empty() && l.bytes().all(|b| b.is_ascii_digit()) => (p, Some(l.parse().ok().filter(|n| *n > 0)?)),
        _ => (s, None),
    };
    Some((tidy(path)?, line))
}

impl Place {
    /// As in `src/main.rs:12`.
    pub fn told(&self) -> String {
        let path = if self.path.is_empty() { "/" } else { &self.path };
        match self.line {
            Some(l) => format!("{path}:{l}"),
            None => path.into(),
        }
    }
}

/// How the web pages of repositories are made.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Host {
    GitHub,
    GitLab,
    Bitbucket,
    Gitea,
    Azure,
}

fn host_of(url: &str) -> Host {
    let host = url.split_once("://").map_or(url, |u| u.1).split(['/', ':']).next().unwrap_or_default().to_lowercase();
    match () {
        _ if host.contains("gitlab") => Host::GitLab,
        _ if host.contains("bitbucket") => Host::Bitbucket,
        _ if host == "dev.azure.com" || host.ends_with(".visualstudio.com") => Host::Azure,
        _ if ["gitea", "codeberg", "forgejo"].iter().any(|h| host.contains(h)) => Host::Gitea,
        _ => Host::GitHub,
    }
}

/// The address of a repository so that two ways to write it are the same: `git@example.com:a/b.git` is `https://example.com/a/b`.
pub fn repository_address(s: &str) -> Option<String> {
    let s = s.trim().trim_end_matches('/');
    let rest = if let Some((scheme, rest)) = s.split_once("://") {
        if !matches!(scheme.to_lowercase().as_str(), "http" | "https" | "ssh" | "git") {
            return None;
        }
        // whoever signs in there is of no concern, and could be a secret
        let (host, path) = rest.split_once('/')?;
        format!("{}/{path}", host.rsplit('@').next()?)
    } else {
        // as SSH has it
        let (host, path) = s.split_once(':')?;
        format!("{}/{}", host.rsplit('@').next().filter(|h| h.contains('.'))?, path.trim_start_matches('/'))
    };
    let rest = rest.strip_suffix(".git").unwrap_or(&rest);
    let (host, path) = rest.split_once('/')?;
    // a port of SSH says nothing about the web
    let host = if s.starts_with("ssh://") { host.split(':').next()? } else { host };
    let fine = !host.is_empty() && !path.is_empty() && !rest.contains(['?', '#', ' ', '"', '<']) && !rest.chars().any(char::is_control);
    fine.then(|| format!("https://{}/{}", host.to_lowercase(), path.trim_matches('/')))
}

/// What an address of a page with code says: the repository, what comes after the branch began, and the line.
#[derive(Debug, PartialEq)]
struct Page {
    repository: String,
    /// The branch and the path together, as nothing tells where a branch ends that has a `/` in it.
    rest: String,
    /// Said by itself if the address does so.
    branch: Option<String>,
    line: Option<u32>,
}

fn plain(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        if b[i] == b'%' {
            out.push(u8::from_str_radix(s.get(i + 1..i + 3)?, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn page(url: &str) -> Option<Page> {
    let url = url.trim();
    if url.len() > 4000 || !(url.starts_with("https://") || url.starts_with("http://")) {
        return None;
    }
    let (url, hash) = url.split_once('#').unwrap_or((url, ""));
    let (url, query) = url.split_once('?').unwrap_or((url, ""));
    let digits = |s: &str| s.chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_digit).collect::<String>().parse::<u32>().ok().filter(|n| *n > 0);
    let line = if hash.starts_with('L') || hash.starts_with("lines-") { digits(hash) } else { None };
    if host_of(url) == Host::Azure {
        let given = |k: &str| query.split('&').find_map(|p| p.strip_prefix(k)?.strip_prefix('=')).and_then(plain);
        let path = given("path").unwrap_or_default();
        let branch = given("version").and_then(|v| v.strip_prefix("GB").map(Into::into));
        return url.contains("/_git/").then_some(())
            .and_then(|_| Some(Page { repository: repository_address(url)?, rest: path.trim_matches('/').into(), branch: Some(branch.unwrap_or_default()), line: given("line").and_then(|l| l.parse().ok()) }));
    }
    let marks: [(&str, bool); 7] = [("/-/blob/", false), ("/-/tree/", false), ("/src/branch/", false), ("/blob/", true), ("/tree/", true), ("/src/", true), ("/raw/", true)];
    for (m, plain_way) in marks {
        let Some((base, rest)) = url.split_once(m) else { continue };
        // with an owner and a name in front of it, and not `/src/` in the name of a page
        let deep = base.split_once("://").map_or(0, |b| b.1.split('/').count());
        if deep < 3 || plain_way && deep > 3 {
            continue;
        }
        return Some(Page { repository: repository_address(base)?, rest: plain(rest)?.trim_matches('/').into(), branch: None, line });
    }
    // the front page of a repository
    let deep = url.split_once("://").map_or(0, |b| b.1.trim_end_matches('/').split('/').count());
    (deep == 3 && query.is_empty() && hash.is_empty()).then(|| repository_address(url)).flatten().map(|repository| Page { repository, rest: String::new(), branch: Some(String::new()), line: None })
}

/// The repository that a link to code is in, whether the landscape knows it or not. Only pages of files and folders count, as any page
/// could be the front page of something.
pub fn repository_in(url: &str) -> Option<String> {
    page(url).filter(|p| !p.rest.is_empty()).map(|p| p.repository)
}

/// Where a link leads to, if that's in one of these repositories.
pub fn place_in(repositories: &BTreeMap<Id, Repository>, url: &str) -> Option<Place> {
    let p = page(url)?;
    let (id, r) = repositories.iter().find(|(_, r)| repository_address(&r.url).is_some_and(|a| a.eq_ignore_ascii_case(&p.repository)))?;
    let (branch, path) = match p.branch {
        Some(b) => (b, p.rest),
        None => {
            // that of the repository can have a `/` in it. Of others only the first part is taken for it
            let own = p.rest.strip_prefix(r.main()).filter(|x| x.is_empty() || x.starts_with('/'));
            let (b, rest) = own.map_or_else(|| p.rest.split_once('/').unwrap_or((&p.rest, "")), |x| (r.main(), x));
            (b.to_string(), rest.to_string())
        }
    };
    let branch = if branch == r.main() { String::new() } else { branch };
    Some(Place { repository: id.clone(), branch, path: tidy(&path)?, line: p.line, extra: Map::new() })
}

fn escaped(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' | b'@' | b'+' | b'(' | b')' => out.push(b as char),
            b => out += &format!("%{b:02X}"),
        }
    }
    out
}

/// The page on the web that shows a place, if its repository has one.
pub fn address_of(repositories: &BTreeMap<Id, Repository>, p: &Place) -> Option<String> {
    let r = repositories.get(&p.repository)?;
    let base = repository_address(&r.url)?;
    let branch = escaped(if p.branch.is_empty() { r.main() } else { &p.branch });
    let path = escaped(&p.path);
    if path.is_empty() && p.branch.is_empty() {
        return Some(base);
    }
    // what has an ending is most likely a file. The others lead from one to the other by themselves
    let file = p.line.is_some() || p.path.rsplit('/').next().is_some_and(|n| n.trim_start_matches('.').contains('.'));
    let what = if file { "blob" } else { "tree" };
    let line = |start: &str| p.line.map(|l| format!("{start}{l}")).unwrap_or_default();
    Some(match host_of(&base) {
        Host::GitHub => format!("{base}/{what}/{branch}/{path}{}", line("#L")),
        Host::GitLab => format!("{base}/-/{what}/{branch}/{path}{}", line("#L")),
        Host::Bitbucket => format!("{base}/src/{branch}/{path}{}", line("#lines-")),
        Host::Gitea => format!("{base}/src/branch/{branch}/{path}{}", line("#L")),
        Host::Azure => format!("{base}?path=/{path}&version=GB{branch}{}", line("&line=")),
    }.trim_end_matches('/').to_string())
}

/// Whether something of this kind can say where it is in the code.
pub fn has_places(k: ObjectKind) -> bool {
    matches!(k, ObjectKind::System | ObjectKind::App | ObjectKind::Store | ObjectKind::Component | ObjectKind::Code)
}

/// Where an object says that it is: its own places, and then those that its links lead to. The second says which link it is.
pub fn places_of(m: &Model, o: &Object) -> Vec<(Place, Option<Id>)> {
    let all = &m.landscape.code.repositories;
    let mut out: Vec<(Place, Option<Id>)> = o.places.iter().take(MOST_PLACES).map(|p| (p.clone(), None)).collect();
    if !all.is_empty() && has_places(o.kind) {
        for l in o.links.iter().take(MOST_PLACES) {
            if let Some(p) = place_in(all, &l.url).filter(|p| !out.iter().any(|x| (&x.0.repository, &x.0.path, x.0.line) == (&p.repository, &p.path, p.line))) {
                out.push((p, Some(l.id.clone())));
            }
        }
    }
    out
}

/// Repositories that links lead to and that the landscape doesn't have yet, with how many links do.
pub fn unknown_repositories(m: &Model) -> Vec<(String, usize)> {
    let known: Vec<String> = m.landscape.code.repositories.values().filter_map(|r| repository_address(&r.url)).map(|a| a.to_lowercase()).collect();
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    for l in m.objects.values().filter(|o| has_places(o.kind)).flat_map(|o| &o.links) {
        if let Some(r) = repository_in(&l.url).filter(|r| !known.contains(&r.to_lowercase())) {
            *out.entry(r).or_default() += 1;
        }
    }
    let mut out: Vec<_> = out.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

/// The repository of a landscape that this is another name or address of.
pub fn repository_named(m: &Model, s: &str) -> Option<Id> {
    let all = &m.landscape.code.repositories;
    let address = repository_address(s);
    let same = |r: &Repository| address.is_some() && repository_address(&r.url).is_some_and(|a| Some(a.to_lowercase()) == address.as_ref().map(|a| a.to_lowercase()));
    all.get_key_value(s).or_else(|| all.iter().find(|(_, r)| same(r))).or_else(|| all.iter().find(|(_, r)| plain_name(&r.name) == plain_name(s))).map(|r| r.0.clone())
}

/// Takes a repository away, along with all that says it's in there.
pub fn without_repository(m: &Model, repository: &str) -> Vec<Command> {
    let fields = |v: Value| if let Value::Object(m) = v { m } else { Map::new() };
    let mut out = vec![];
    for o in m.objects.values().filter(|o| o.places.iter().any(|p| p.repository == repository)) {
        let left: Vec<&Place> = o.places.iter().filter(|p| p.repository != repository).collect();
        let left = if left.is_empty() { Value::Null } else { serde_json::json!(left) };
        out.push(Command::Patch { kind: Kind::Object, id: o.id.clone(), fields: fields(serde_json::json!({ "places": left })) });
    }
    let start = format!("{repository}:");
    let passed: Map<String, Value> = m.landscape.code.passed.keys().filter(|k| k.starts_with(&start)).map(|k| (k.clone(), Value::Null)).collect();
    out.push(Command::Patch { kind: Kind::Landscape, id: m.landscape.id.clone(), fields: fields(serde_json::json!({ "code": { "repositories": { repository: null }, "passed": passed } })) });
    out
}

/// An object at a place, with how far in it is and the line.
type Owned = (Id, usize, Option<u32>);

/// Which object each file is of. Made once, and asked for each file.
pub struct Owners {
    /// By the repository and then by the folder or file.
    at: HashMap<Id, HashMap<String, Vec<Owned>>>,
}

impl Owners {
    pub fn new(m: &Model) -> Owners {
        let mut at: HashMap<Id, HashMap<String, Vec<Owned>>> = HashMap::new();
        for o in m.objects.values().filter(|o| has_places(o.kind)) {
            for (p, _) in places_of(m, o) {
                let l = at.entry(p.repository).or_default().entry(p.path).or_default();
                if !l.iter().any(|x| x.0 == o.id && x.2 == p.line) {
                    l.push((o.id.clone(), o.kind.depth(), p.line));
                }
            }
        }
        Owners { at }
    }

    /// The objects that a file or a folder is of: those of the longest path that it's in, and of these the most inner ones. With a line,
    /// what begins at the nearest line above comes first in a file that several are in. Several can have the same place.
    pub fn of(&self, repository: &str, path: &str, line: Option<u32>) -> Vec<Id> {
        self.with_way(repository, path, line).1
    }

    /// The same, with the folder or the file that they said.
    pub fn with_way(&self, repository: &str, path: &str, line: Option<u32>) -> (String, Vec<Id>) {
        let Some(all) = self.at.get(repository) else { return Default::default() };
        let mut now = path;
        loop {
            if let Some(l) = all.get(now) {
                // those at a line are only meant with one, unless there's nothing else
                let above = line.and_then(|n| l.iter().filter_map(|x| x.2).filter(|x| *x <= n).max());
                let by_line: Vec<_> = l.iter().filter(|x| above.is_some() && x.2 == above).collect();
                let whole: Vec<_> = l.iter().filter(|x| x.2.is_none()).collect();
                let some = if !by_line.is_empty() { by_line } else if !whole.is_empty() { whole } else { l.iter().collect() };
                let deepest = some.iter().map(|x| x.1).max().unwrap_or_default();
                let mut out: Vec<Id> = some.into_iter().filter(|x| x.1 == deepest).map(|x| x.0.clone()).collect();
                out.dedup();
                return (now.into(), out);
            }
            if now.is_empty() {
                return Default::default();
            }
            now = now.rsplit_once('/').map_or("", |p| p.0);
        }
    }

    /// Whether nothing says where it is.
    pub fn is_empty(&self) -> bool {
        self.at.is_empty()
    }

    /// All folders and files of a repository that something is at.
    pub fn paths(&self, repository: &str) -> impl Iterator<Item = (&String, impl Iterator<Item = &Id>)> {
        self.at.get(repository).into_iter().flatten().map(|(p, l)| (p, l.iter().map(|x| &x.0)))
    }
}

/// The owner of an object for a list of names: those of its own, or of the nearest that it's in.
pub fn owner_names(m: &Model, o: &Arc<Object>) -> Vec<String> {
    super::ownership::owners(m, o).0.into_iter().filter_map(|t| m.teams.get(t)).map(|t| t.name.clone()).collect()
}

/// A link that could be kept as a place in place of it.
pub fn is_code_link(m: &Model, l: &Link) -> bool {
    place_in(&m.landscape.code.repositories, &l.url).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> BTreeMap<Id, Repository> {
        let r = |url: &str, branch: &str| Repository { name: "R".into(), url: url.into(), branch: branch.into(), extra: Map::new() };
        BTreeMap::from([
            ("a".into(), r("https://github.com/example/shop", "")),
            ("b".into(), r("git@gitlab.example.com:group/part/bank.git", "team/next")),
            ("c".into(), r("https://bitbucket.org/example/post/", "master")),
            ("d".into(), r("https://dev.azure.com/example/Sales/_git/orders", "")),
            ("e".into(), r("https://codeberg.org/example/map", "")),
        ])
    }

    #[test]
    fn links_to_code_are_places_and_places_are_links() {
        let all = all();
        for (url, id, branch, path, line) in [
            ("https://github.com/example/shop/blob/main/services/api/main.go#L12-L20", "a", "", "services/api/main.go", Some(12)),
            ("https://github.com/Example/Shop/tree/fix/services/api/", "a", "fix", "services/api", None),
            ("https://github.com/example/shop", "a", "", "", None),
            ("https://gitlab.example.com/group/part/bank/-/tree/team/next/lib", "b", "", "lib", None),
            ("https://gitlab.example.com/group/part/bank/-/blob/old/a%20b/x.rb#L3", "b", "old", "a b/x.rb", Some(3)),
            ("https://bitbucket.org/example/post/src/master/app/a.py#lines-7", "c", "", "app/a.py", Some(7)),
            ("https://dev.azure.com/example/Sales/_git/orders?path=/src/Api/Startup.cs&version=GBmain&line=9", "d", "", "src/Api/Startup.cs", Some(9)),
            ("https://codeberg.org/example/map/src/branch/main/src/lib.rs#L5", "e", "", "src/lib.rs", Some(5)),
        ] {
            let p = place_in(&all, url).unwrap_or_else(|| panic!("{url}"));
            assert_eq!((p.repository.as_str(), p.branch.as_str(), p.path.as_str(), p.line), (id, branch, path, line), "{url}");
            // and the same back
            let back = address_of(&all, &p).unwrap();
            assert_eq!(place_in(&all, &back).as_ref(), Some(&p), "{back}");
        }
        for none in ["https://github.com/example/other/blob/main/x", "https://github.com/example/shop/issues/4", "https://example.com/a/b/c/blob/main/x", "javascript:alert(1)", "",
            "https://github.com/example/shop/blob/main/../../x", "https://github.com/example/shop/blob/main/%zz"] {
            assert_eq!(place_in(&all, none), None, "{none}");
        }
        assert_eq!(repository_address("https://ann:secret@example.com/a/b.git").as_deref(), Some("https://example.com/a/b"));
        assert_eq!(repository_address("ssh://git@example.com:2222/a/b.git").as_deref(), Some("https://example.com/a/b"));
        assert_eq!(repository_address("file:///home/x"), None);
    }

    #[test]
    fn paths_stay_in_the_repository() {
        assert_eq!(tidy("./src//api/").as_deref(), Some("src/api"));
        assert_eq!(tidy("src\\api").as_deref(), Some("src/api"));
        assert_eq!(tidy("/").as_deref(), Some(""));
        for bad in ["../x", "a/../../x", "C:\\x", "~/x", "a\nb"] {
            assert_eq!(tidy(bad), None, "{bad}");
        }
        assert_eq!(typed("src/a.rs:12"), Some(("src/a.rs".into(), Some(12))));
        assert_eq!(typed("src/a.rs:0"), None);
        assert_eq!(typed("src/a:b"), Some(("src/a:b".into(), None)));
    }
}
