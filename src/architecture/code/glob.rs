//! Which files something is about: `src/**/*.ts`, `{a,b}/*.rs`, and what `.gitignore` leaves out. All of it becomes regular expressions of
//! a kind that takes no longer than a text is long, whatever they are, so nobody can stop the app with one.

use regex::{Regex, RegexBuilder, RegexSet, RegexSetBuilder};

/// How long a pattern can be, and how much memory one takes at the most once it's ready.
pub const MOST_PATTERN: usize = 1000;
const MOST_SIZE: usize = 2 << 20;
/// How many lines of a `.gitignore` are looked at.
const MOST_LINES: usize = 3000;

/// A regular expression as somebody wrote it. The error is one line for them.
pub fn pattern(s: &str) -> Result<Regex, String> {
    if s.len() > MOST_PATTERN {
        return Err(format!("it's longer than {MOST_PATTERN} letters"));
    }
    RegexBuilder::new(s).size_limit(MOST_SIZE).dfa_size_limit(MOST_SIZE).nest_limit(60).build().map_err(|e| match e {
        regex::Error::CompiledTooBig(_) => "it's too large once it's written out".into(),
        // the last line says what's wrong, and those before it where
        e => e.to_string().lines().last().unwrap_or_default().trim_start_matches("error: ").to_string(),
    })
}

/// What a glob is as a regular expression, without what it begins and ends with.
fn written(glob: &str) -> Result<String, String> {
    let mut out = String::new();
    let c: Vec<char> = glob.chars().collect();
    let (mut i, mut open) = (0, 0);
    while i < c.len() {
        match c[i] {
            '*' if c.get(i + 1) == Some(&'*') => {
                let begins = i == 0 || c[i - 1] == '/';
                while c.get(i + 1) == Some(&'*') {
                    i += 1;
                }
                match c.get(i + 1) {
                    // any number of folders, also none
                    Some('/') if begins => {
                        out += "(?:[^/]+/)*";
                        i += 1;
                    }
                    _ => out += ".*",
                }
            }
            '*' => out += "[^/]*",
            '?' => out += "[^/]",
            '[' => {
                let end = (i + 1..c.len()).find(|e| c[*e] == ']' && *e > i + 1 + usize::from(matches!(c.get(i + 1), Some('!' | '^'))));
                match end {
                    Some(end) => {
                        let mut inner = &c[i + 1..end];
                        out.push('[');
                        if let Some('!' | '^') = inner.first() {
                            out += "^/";
                            inner = &inner[1..];
                        }
                        for x in inner {
                            if matches!(x, '\\' | '[' | ']' | '^' | '&' | '~') {
                                out.push('\\');
                            }
                            out.push(*x);
                        }
                        out.push(']');
                        i = end;
                    }
                    None => out += "\\[",
                }
            }
            '{' if c[i..].contains(&'}') => {
                open += 1;
                if open > 10 {
                    return Err("there are too many braces in it".into());
                }
                out += "(?:";
            }
            '}' if open > 0 => {
                open -= 1;
                out.push(')');
            }
            ',' if open > 0 => out.push('|'),
            '\\' if i + 1 < c.len() => {
                i += 1;
                out += &regex::escape(&c[i].to_string());
            }
            x => out += &regex::escape(&x.to_string()),
        }
        i += 1;
    }
    if open > 0 { Err("a brace isn't closed".into()) } else { Ok(out) }
}

/// Some files, by one pattern or several with commas between them that aren't in braces. Without a `/` it's about names in any folder.
#[derive(Clone, Debug)]
pub struct Glob(RegexSet, bool);

/// The parts of a list with commas, but not those in braces.
fn parts(s: &str) -> Vec<String> {
    let (mut out, mut deep, mut plain) = (vec![String::new()], 0, false);
    for c in s.chars() {
        match c {
            // what comes after it means nothing but itself
            _ if plain => {}
            '{' => deep += 1,
            '}' => deep -= 1,
            _ => {}
        }
        let splits = c == ',' && deep <= 0 && !plain;
        plain = c == '\\' && !plain;
        if splits { out.push(String::new()) } else if let Some(l) = out.last_mut() { l.push(c) }
    }
    out.into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}

impl Glob {
    /// Nothing is for all files.
    pub fn new(s: &str) -> Result<Glob, String> {
        if s.len() > MOST_PATTERN {
            return Err(format!("it's longer than {MOST_PATTERN} letters"));
        }
        let mut all = vec![];
        for p in parts(s) {
            let p = p.trim_start_matches("./");
            // as Git has it, one in front says that it's only at the top
            let (top, p) = (p.starts_with('/'), p.trim_start_matches('/'));
            let w = written(p.trim_end_matches('/'))?;
            // a folder has all that's in it
            all.push(match top || p.trim_end_matches('/').contains('/') {
                true => format!("^{w}(?:/.*)?$"),
                false if p.ends_with('/') => format!("^(?:.*/)?{w}/.*$"),
                false => format!("^(?:.*/)?{w}$"),
            });
        }
        let empty = all.is_empty();
        let set = RegexSetBuilder::new(all).size_limit(MOST_SIZE).build().map_err(|_| "this can't be understood".to_string())?;
        Ok(Glob(set, empty))
    }

    /// The pattern for this file alone, whatever it's called: `pages/[id].ts` has signs in it that mean something else.
    pub fn only(path: &str) -> String {
        let odd = |c: char| matches!(c, '*' | '?' | '[' | ']' | '{' | '}' | ',' | '\\');
        let own: String = path.chars().flat_map(|c| odd(c).then_some('\\').into_iter().chain([c])).collect();
        if path.contains('/') { own } else { format!("/{own}") }
    }

    /// Whether it says nothing, and so is for all files.
    pub fn is_empty(&self) -> bool {
        self.1
    }

    pub fn fits(&self, path: &str) -> bool {
        self.1 || self.0.is_match(path)
    }
}

/// What the `.gitignore` of a folder leaves out.
#[derive(Clone, Debug)]
pub struct Ignore {
    all: RegexSet,
    /// Whether a line brings something back, and whether it's only for folders.
    lines: Vec<(bool, bool)>,
}

impl Ignore {
    /// Lines that can't be understood are passed over, as Git does.
    pub fn read(text: &str) -> Ignore {
        let (mut all, mut lines) = (vec![], vec![]);
        for l in text.trim_start_matches('\u{feff}').lines().take(MOST_LINES) {
            let l = if l.ends_with("\\ ") { l } else { l.trim_end() };
            if l.is_empty() || l.starts_with('#') || l.len() > MOST_PATTERN {
                continue;
            }
            let (back, l) = l.strip_prefix('!').map_or((false, l), |l| (true, l));
            let (folder, l) = l.strip_suffix('/').map_or((false, l), |l| (true, l));
            let here = l.contains('/');
            let l = l.trim_start_matches('/');
            // braces mean nothing to Git
            let Ok(w) = written(&l.replace('{', "\\{").replace('}', "\\}")) else { continue };
            let w = if here { format!("^{w}$") } else { format!("^(?:.*/)?{w}$") };
            if RegexBuilder::new(&w).size_limit(1 << 18).build().is_ok() {
                all.push(w);
                lines.push((back, folder));
            }
        }
        match RegexSetBuilder::new(&all).size_limit(20 << 20).dfa_size_limit(4 << 20).build() {
            Ok(set) => Ignore { all: set, lines },
            Err(_) => Ignore { all: RegexSet::empty(), lines: vec![] },
        }
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// What it says of a path that begins in its folder: left out, brought back, or nothing. The last line that fits counts.
    pub fn says(&self, path: &str, folder: bool) -> Option<bool> {
        let fits = self.all.matches(path).into_iter().rfind(|i| folder || !self.lines[*i].1)?;
        Some(!self.lines[fits].0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs_fit_as_people_expect() {
        for (glob, yes, no) in [
            ("src/**/*.ts", &["src/a.ts", "src/x/y/a.ts"][..], &["a.ts", "lib/src/a.ts", "src/a.tsx"][..]),
            ("*.{ts,tsx}", &["a.ts", "x/y/b.tsx"], &["a.js", "ts"]),
            ("src/api", &["src/api/main.rs", "src/api"], &["src/api2/x", "x/src/api/y"]),
            ("**/test/**", &["test/a", "x/test/a/b"], &["tests/a", "test"]),
            ("a[!b-d].rs, b?.rs", &["ae.rs", "x/b1.rs"], &["ab.rs", "b.rs", "a/.rs"]),
            ("src/[ab]/*.rs", &["src/a/x.rs"], &["src/c/x.rs", "src/a/b/x.rs"]),
            ("app(1)+.js", &["app(1)+.js"], &["app11.js"]),
            ("lib/", &["lib/a", "x/lib/b"], &["lib", "library/a"]),
            ("", &["anything"], &[]),
        ] {
            let g = Glob::new(glob).unwrap();
            yes.iter().for_each(|p| assert!(g.fits(p), "{glob} should fit {p}"));
            no.iter().for_each(|p| assert!(!g.fits(p), "{glob} shouldn't fit {p}"));
        }
        for bad in ["{a", "{a,{b}"] {
            // a brace that isn't closed is one like any other, or an error. Never a panic
            let _ = Glob::new(bad);
        }
        assert!(Glob::new(&"*".repeat(2000)).is_err());
    }

    #[test]
    fn what_git_leaves_out_is_left_out() {
        let i = Ignore::read("# built\n/out\n*.log\n!keep.log\nnode_modules/\ndoc/*.html\n**/gen/\na{b\n\\#x\n");
        let says = |p: &str, d: bool| i.says(p, d);
        assert_eq!(says("out", true), Some(true));
        assert_eq!(says("src/out", true), None);
        assert_eq!(says("x/a.log", false), Some(true));
        assert_eq!(says("x/keep.log", false), Some(false));
        assert_eq!(says("node_modules", true), Some(true));
        assert_eq!(says("node_modules", false), None);
        assert_eq!(says("a/node_modules", true), Some(true));
        assert_eq!(says("doc/a.html", false), Some(true));
        assert_eq!(says("doc/x/a.html", false), None);
        assert_eq!(says("x/gen", true), Some(true));
        assert_eq!(says("a{b", false), Some(true));
        assert_eq!(says("#x", false), Some(true));
        assert!(Ignore::read("").is_empty());
    }

    #[test]
    fn no_pattern_takes_forever() {
        let slow = "a".repeat(60_000);
        for p in ["(a+)+$", "(a|a)*b", "(.*)*x", "(a*)*c"] {
            let r = pattern(p).unwrap();
            let begun = std::time::Instant::now();
            r.is_match(&slow);
            assert!(begun.elapsed().as_secs() < 5, "{p}");
        }
        assert!(pattern("(").is_err());
        assert!(pattern(r"(\w{500}){500}").is_err());
        assert!(pattern(&"(".repeat(500)).is_err());
    }
}
