//! Reads a folder with code on this computer: what files there are, what `.gitignore` leaves out, and the text of some. It only reads.
//! Nothing is run, not even Git, links are never followed, and nothing outside of the folder is looked at.

use crate::architecture::code::{Ignore, Tree};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// How many files are looked at, how many entries in all, how far down, and how large a file can be to be read.
pub const MOST_FILES: usize = 200_000;
pub const MOST_ENTRIES: usize = 1_000_000;
pub const MOST_DEEP: usize = 64;
pub const MOST_BYTES: u64 = 1 << 20;
const MOST_IGNORE: u64 = 256 << 10;
/// So many of those that were passed over are remembered.
const MOST_PASSED: usize = 2000;

/// What's never written by hand, whatever `.gitignore` says.
const NEVER: [&str; 11] = [".git", ".hg", ".svn", "node_modules", "bower_components", "__pycache__", "site-packages", ".venv", "venv", ".tox", "Pods"];
/// The same where there's no `.gitignore` that says it better, as these are also names that people give.
const RATHER: [&str; 8] = ["target", "dist", "build", "out", "bin", "obj", "vendor", "coverage"];

/// Where a repository comes from, by its own files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Origin {
    /// As it's written there, or as [`crate::architecture::code::repository_address`] has it if that can read it.
    pub url: Option<String>,
    pub branch: Option<String>,
}

/// A text of a file that's at most so long. A link isn't followed.
fn short(p: &Path, most: u64) -> Option<String> {
    let kind = fs::symlink_metadata(p).ok()?;
    if !kind.is_file() || kind.len() > most {
        return None;
    }
    let mut b = vec![];
    fs::File::open(p).ok()?.take(most).read_to_end(&mut b).ok()?;
    Some(String::from_utf8_lossy(&b).into_owned())
}

/// All files in a folder, but for what `.gitignore` leaves out and what was fetched or built. `stop` ends it early.
pub fn look(root: &Path, stop: &AtomicBool) -> Result<Tree, String> {
    look_at(root, stop, MOST_ENTRIES)
}

/// The same for no more than so many entries.
fn look_at(root: &Path, stop: &AtomicBool, most: usize) -> Result<Tree, String> {
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let top = fs::read_dir(&root).map_err(|e| e.to_string())?;
    drop(top);
    let (mut files, mut passed, mut cut, mut seen) = (vec![], vec![], false, 0usize);
    // each with its path in here, how deep it is, and what's ignored there and above: where that begins, and what it says
    type Ignored = std::rc::Rc<(usize, Ignore, Option<Rules>)>;
    #[derive(Clone)]
    struct Rules(Ignored);
    let mut next: Vec<(PathBuf, String, usize, Option<Rules>)> = vec![(root, String::new(), 0, None)];
    let mut first_ignores = false;
    'all: while let Some((dir, path, deep, mut rules)) = next.pop() {
        if stop.load(Ordering::Relaxed) {
            return Err("it was stopped".into());
        }
        if let Some(i) = short(&dir.join(".gitignore"), MOST_IGNORE).map(|t| Ignore::read(&t)).filter(|i| !i.is_empty()) {
            rules = Some(Rules((if path.is_empty() { 0 } else { path.len() + 1 }, i, rules).into()));
            first_ignores |= deep == 0;
        }
        let Ok(all) = fs::read_dir(&dir) else { continue };
        for e in all.flatten() {
            seen += 1;
            if seen > most || files.len() >= MOST_FILES {
                cut = true;
                break 'all;
            }
            let (Ok(kind), Ok(name)) = (e.file_type(), e.file_name().into_string()) else { continue };
            // a name with these in it would be another path elsewhere
            if name.contains(['/', '\\']) || name.chars().any(char::is_control) {
                continue;
            }
            let at = if path.is_empty() { name.clone() } else { format!("{path}/{name}") };
            let folder = kind.is_dir();
            // the nearest file that says anything counts
            let mut out = None;
            let mut now = rules.as_ref();
            while let (None, Some(r)) = (out, now) {
                out = r.0.1.says(&at[r.0.0..], folder);
                now = r.0.2.as_ref();
            }
            let never = folder && (NEVER.contains(&name.as_str()) || !first_ignores && RATHER.contains(&name.as_str()));
            if out == Some(true) || never {
                if folder && passed.len() < MOST_PASSED {
                    passed.push(at);
                }
                continue;
            }
            if !folder {
                // also a link, which has a name here and nothing else
                files.push(at);
            } else if deep < MOST_DEEP {
                next.push((e.path(), at, deep + 1, rules.clone()));
            } else {
                cut = true;
            }
        }
    }
    passed.sort();
    let mut t = Tree::new(files);
    (t.cut, t.passed) = (cut, passed);
    Ok(t)
}

/// Whether a file may well hold a password or a key, so that nothing reads it. Those of Git can have one in an address.
pub fn is_secret(path: &str) -> bool {
    if path.split('/').any(|p| p.eq_ignore_ascii_case(".git")) {
        return true;
    }
    let n = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let sample = n.ends_with(".example") || n.ends_with(".sample") || n.ends_with(".template");
    (n == ".env" || n.starts_with(".env.")) && !sample || ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].iter().any(|s| n.starts_with(s)) || [".pem", ".key", ".p12", ".pfx", ".jks", ".kdbx"].iter().any(|e| n.ends_with(e))
        || matches!(n.as_str(), ".npmrc" | ".pypirc" | ".netrc" | "credentials.json" | ".htpasswd")
}

/// The text of a file in a folder. If it isn't given, the error says why in a few words.
pub fn text(root: &Path, path: &str) -> Result<String, &'static str> {
    text_of(root, path, MOST_BYTES)
}

fn text_of(root: &Path, path: &str, most: u64) -> Result<String, &'static str> {
    if is_secret(path) {
        return Err("may hold a secret");
    }
    let root = fs::canonicalize(root).map_err(|_| "can't be read")?;
    let p = root.join(path);
    let kind = fs::symlink_metadata(&p).map_err(|_| "can't be read")?;
    if kind.file_type().is_symlink() {
        return Err("is a link");
    }
    if !kind.is_file() {
        return Err("isn't a file");
    }
    if kind.len() > most {
        return Err("is too large");
    }
    // a folder on the way can be a link since it was looked at. What's read is where it really is, which has no link in it
    let real = fs::canonicalize(&p).ok().filter(|p| p.starts_with(&root)).ok_or("is a link")?;
    let mut b = vec![];
    fs::File::open(&real).and_then(|f| f.take(most).read_to_end(&mut b)).map_err(|_| "can't be read")?;
    if b[..b.len().min(8000)].contains(&0) {
        return Err("isn't text");
    }
    Ok(String::from_utf8(b).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
}

/// The files of a folder as those of a model, see [`crate::architecture::hand::Shelf`]. They can be larger than others that are read.
pub struct OnDisk {
    root: PathBuf,
    /// Its files with a model in them, once somebody asks.
    names: std::cell::OnceCell<Vec<String>>,
}

impl OnDisk {
    pub fn new(root: &Path) -> OnDisk {
        OnDisk { root: root.into(), names: Default::default() }
    }
}

impl crate::architecture::hand::Shelf for OnDisk {
    fn text(&self, path: &str) -> Result<String, String> {
        text_of(&self.root, path, crate::architecture::MOST_BYTES as u64).map_err(|e| format!("it {e}"))
    }

    fn names(&self) -> Vec<String> {
        let is = |f: &String| [".yaml", ".yml", ".json", ".dsl", ".c4", ".likec4"].iter().any(|e| f.to_ascii_lowercase().ends_with(e));
        // somebody waits for it, and a file can also lie in a folder with everything they have
        self.names.get_or_init(|| look_at(&self.root, &AtomicBool::new(false), 20_000).map(|t| t.files.into_iter().filter(is).take(5000).collect()).unwrap_or_default()).clone()
    }
}

/// Files in a ZIP.
pub fn zipped(all: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    for (n, b) in all {
        z.start_file(n.as_str(), zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        z.write_all(b).map_err(|e| e.to_string())?;
    }
    z.finish().map(|c| c.into_inner()).map_err(|e| e.to_string())
}

/// Where the repository in a folder comes from, and which branch it's at.
pub fn origin(root: &Path) -> Origin {
    let mut git = root.join(".git");
    // one that was made beside another says where that is
    if let Some(t) = short(&git, 4096) {
        let Some(p) = t.trim().strip_prefix("gitdir:").map(str::trim) else { return Origin::default() };
        git = root.join(p);
    }
    let branch = short(&git.join("HEAD"), 4096).and_then(|h| h.trim().strip_prefix("ref: refs/heads/").map(Into::into));
    let common = short(&git.join("commondir"), 4096).map_or_else(|| git.clone(), |c| git.join(c.trim()));
    let mut url: Option<String> = None;
    let mut inside = false;
    for l in short(&common.join("config"), 256 << 10).unwrap_or_default().lines().map(str::trim) {
        if l.starts_with('[') {
            inside = l == "[remote \"origin\"]";
        } else if let Some(v) = l.strip_prefix("url").map(str::trim_start).and_then(|v| v.strip_prefix('=')).filter(|_| inside && url.is_none()) {
            url = Some(v.trim().into());
        }
    }
    Origin { url: url.and_then(|u| crate::architecture::code::repository_address(&u)), branch }
}

/// The nearest folder around a path that's a repository, or the folder itself.
pub fn top_of(path: &Path) -> PathBuf {
    let start = fs::canonicalize(path).unwrap_or_else(|_| path.into());
    let start = if start.is_file() { start.parent().map(Into::into).unwrap_or(start) } else { start };
    start.ancestors().find(|p| p.join(".git").exists()).map_or_else(|| start.clone(), Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(PathBuf);

    impl Dir {
        fn new(name: &str) -> Dir {
            let p = std::env::temp_dir().join(format!("excalipanel-folder-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Dir(p)
        }
        fn put(&self, path: &str, text: &str) {
            let p = self.0.join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_folder_is_looked_at_without_what_is_left_out() {
        let d = Dir::new("look");
        for (p, t) in [
            (".gitignore", "/out/\n*.log\n"), ("src/a.rs", ""), ("src/out/b.rs", ""), ("out/c.rs", ""), ("x.log", ""), ("src/bin/d.rs", ""), ("node_modules/e/index.js", ""),
            ("web/.gitignore", "gen\n!keep.log\n"), ("web/gen/f.ts", ""), ("web/keep.log", ""), ("web/other.log", ""), (".git/config", "[core]\n[remote \"origin\"]\n\turl = git@example.com:a/shop.git\n"),
            (".git/HEAD", "ref: refs/heads/team/next\n"),
        ] {
            d.put(p, t);
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc", d.0.join("etc")).unwrap();
            std::os::unix::fs::symlink("/etc/passwd", d.0.join("names")).unwrap();
        }
        let t = look(&d.0, &AtomicBool::new(false)).unwrap();
        let files: Vec<&str> = t.files.iter().map(String::as_str).filter(|f| *f != "etc" && *f != "names").collect();
        assert_eq!(files, [".gitignore", "src/a.rs", "src/bin/d.rs", "src/out/b.rs", "web/.gitignore", "web/keep.log"]);
        assert_eq!(t.passed, [".git", "node_modules", "out", "web/gen"]);
        assert!(!t.is_folder("etc") && t.has("web/gen/f.ts"));
        #[cfg(unix)]
        for l in ["names", "etc/passwd"] {
            assert_eq!(text(&d.0, l), Err("is a link"), "{l}");
        }
        assert!(text(&d.0, "../../etc/passwd").is_err());
        assert_eq!(origin(&d.0), Origin { url: Some("https://example.com/a/shop".into()), branch: Some("team/next".into()) });
        assert_eq!(top_of(&d.0.join("src")), fs::canonicalize(&d.0).unwrap());
        assert!(look(&d.0, &AtomicBool::new(true)).is_err());
        assert!(look(&d.0.join("none"), &AtomicBool::new(false)).is_err());
    }

    #[test]
    fn only_texts_are_read_and_never_secrets() {
        let d = Dir::new("text");
        d.put("a.txt", "ä");
        d.put(".env", "KEY=1");
        d.put(".git/config", "[remote \"origin\"]\n\turl = https://ann:key@example.com/a/b\n");
        d.put(".env.example", "KEY=");
        fs::write(d.0.join("b.bin"), [1, 0, 2]).unwrap();
        fs::write(d.0.join("large"), vec![b'a'; MOST_BYTES as usize + 1]).unwrap();
        assert_eq!(text(&d.0, "a.txt").as_deref(), Ok("ä"));
        assert_eq!(text(&d.0, ".env"), Err("may hold a secret"));
        assert_eq!(text(&d.0, ".git/config"), Err("may hold a secret"));
        assert_eq!(text(&d.0, ".env.example").as_deref(), Ok("KEY="));
        assert_eq!(text(&d.0, "b.bin"), Err("isn't text"));
        assert_eq!(text(&d.0, "large"), Err("is too large"));
    }
}
