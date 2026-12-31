//! What a file of code takes from others, read line by line. No program is understood here: what's written in the usual way is found, and
//! what's put together while it runs, or begins in the middle of a line, isn't.

use super::Tree;
use super::tree::joined;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// How many lines of a file are looked at, and how long one can be.
const MOST_LINES: usize = 50_000;
const LONGEST: usize = 2000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Script,
    Python,
    /// Java, Kotlin, Scala and Groovy.
    Java,
    DotNet,
    Go,
    Rust,
    Php,
    Ruby,
    C,
    Swift,
    Dart,
}

impl Lang {
    /// By the ending of a file. Nothing for those whose imports aren't read.
    pub fn of(path: &str) -> Option<Lang> {
        let e = path.rsplit('/').next()?.rsplit_once('.')?.1.to_ascii_lowercase();
        Some(match e.as_str() {
            "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts" | "vue" | "svelte" => Lang::Script,
            "py" => Lang::Python,
            "java" | "kt" | "kts" | "scala" | "groovy" => Lang::Java,
            "cs" | "fs" => Lang::DotNet,
            "go" => Lang::Go,
            "rs" => Lang::Rust,
            "php" => Lang::Php,
            "rb" => Lang::Ruby,
            "c" | "h" | "cc" | "cpp" | "hpp" | "cxx" | "m" | "mm" => Lang::C,
            "swift" => Lang::Swift,
            "dart" => Lang::Dart,
            _ => return None,
        })
    }
}

/// Something that a file takes from elsewhere, as it's written there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    pub what: String,
    /// Counted from 1.
    pub line: usize,
}

macro_rules! says {
    ($name:ident, $re:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($re).expect("it's written here"));
    };
}

says!(FROM, r#"(?:^|[\s}])from\s*['"]([^'"]+)['"]"#);
says!(BARE, r#"^\s*import\s*['"]([^'"]+)['"]"#);
says!(CALL, r#"\b(?:require|import)\s*\(\s*['"]([^'"]+)['"]"#);
says!(PY_FROM, r"^\s*from\s+([.\w]+)\s+import\s+(.*)");
says!(PY, r"^\s*import\s+([\w., ]+)");
says!(JAVA, r"^\s*import\s+(?:static\s+)?([\w.]+)");
says!(CS, r"^\s*(?:global\s+)?using\s+(?:static\s+)?(?:\w+\s*=\s*)?([A-Za-z_][\w.]*)\s*;");
says!(FS, r"^\s*open\s+([\w.]+)");
says!(GO, r#"^\s*(?:import\s+)?(?:[\w.]+\s+)?"([^"]+)"\s*(?://.*)?$"#);
says!(RUST, r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:use|extern\s+crate)\s+(?:::)?([\w:]+)");
says!(PHP, r"^\s*use\s+(?:function\s+|const\s+)?\\?([\w\\]+)");
says!(PHP_FILE, r#"\b(?:require|include)(?:_once)?\b[^'"]*['"]/?([^'"]+)['"]"#);
says!(RUBY, r#"^\s*require(_relative)?\s*\(?\s*['"]([^'"]+)['"]"#);
says!(C, r#"^\s*#\s*(?:include|import)\s*["<]([^">]+)[">]"#);
says!(SWIFT, r"^\s*(?:@\w+\s+)*import\s+(?:(?:struct|class|enum|protocol|func)\s+)?([\w.]+)");
says!(DART, r#"^\s*(?:import|export|part)\s+['"]([^'"]+)['"]"#);

/// All that a file imports, in the order of its lines.
pub fn imports(lang: Lang, text: &str) -> Vec<Import> {
    let mut out: Vec<Import> = vec![];
    let mut inside = false;
    // the first letters of what isn't code
    let quiet: &[&str] = match lang {
        Lang::Python | Lang::Ruby => &["#"],
        Lang::Php => &["#", "//", "*", "/*"],
        _ => &["//", "*", "/*"],
    };
    for (i, l) in text.lines().take(MOST_LINES).enumerate().filter(|l| l.1.len() <= LONGEST) {
        let t = l.trim_start();
        if t.is_empty() || quiet.iter().any(|q| t.starts_with(q)) {
            continue;
        }
        let mut put = |s: &str| {
            let s = s.trim().trim_end_matches(['.', ':']);
            if !s.is_empty() || l.contains("from .") {
                out.push(Import { what: s.into(), line: i + 1 });
            }
        };
        let one = |r: &Regex| r.captures(l).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
        match lang {
            Lang::Script => {
                if let Some(s) = one(&FROM).or_else(|| one(&BARE)) {
                    put(&s);
                } else {
                    CALL.captures_iter(l).for_each(|c| put(&c[1]));
                }
            }
            Lang::Python => {
                if let Some(c) = PY_FROM.captures(l) {
                    let from = &c[1];
                    // `from . import a, b` names the files after it
                    if from.bytes().all(|b| b == b'.') {
                        for n in c[2].split(',').map(|n| n.trim().trim_matches(['(', ')']).split_whitespace().next().unwrap_or_default()).filter(|n| !n.is_empty()) {
                            put(&format!("{from}{n}"));
                        }
                    } else {
                        put(from);
                    }
                } else if let Some(s) = one(&PY) {
                    s.split(',').for_each(|n| put(n.split_whitespace().next().unwrap_or_default()));
                }
            }
            Lang::Java => one(&JAVA).iter().for_each(|s| put(s)),
            Lang::DotNet => one(&CS).or_else(|| one(&FS)).iter().for_each(|s| put(s)),
            Lang::Go => {
                if t.starts_with("import") && t.contains('(') {
                    inside = true;
                } else if inside && t.starts_with(')') {
                    inside = false;
                } else if inside || t.starts_with("import") {
                    one(&GO).iter().for_each(|s| put(s));
                }
            }
            Lang::Rust => one(&RUST).iter().for_each(|s| put(s)),
            Lang::Php => one(&PHP).or_else(|| one(&PHP_FILE)).iter().for_each(|s| put(s)),
            Lang::Ruby => {
                if let Some(c) = RUBY.captures(l) {
                    let own = c.get(1).is_some() && !c[2].starts_with('.');
                    put(&if own { format!("./{}", &c[2]) } else { c[2].to_string() });
                }
            }
            Lang::C => one(&C).iter().for_each(|s| put(s)),
            Lang::Swift => one(&SWIFT).iter().for_each(|s| put(s)),
            Lang::Dart => one(&DART).iter().for_each(|s| put(s)),
        }
    }
    out
}

/// Finds out which file or folder of the repository something is that's imported.
pub struct Finder<'a> {
    t: &'a Tree,
    /// The folders by the last part of their paths, in small letters.
    by_name: HashMap<String, Vec<&'a str>>,
}

fn up(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |p| p.0)
}

/// A path from a folder on, with `.` and `..` in it.
fn walked(from: &str, way: &str) -> Option<String> {
    let mut out: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
    for p in way.split('/') {
        match p {
            "" | "." => {}
            ".." => drop(out.pop()?),
            p => out.push(p),
        }
    }
    Some(out.join("/"))
}

impl<'a> Finder<'a> {
    pub fn new(t: &'a Tree) -> Finder<'a> {
        let mut by_name: HashMap<String, Vec<&'a str>> = HashMap::new();
        for (p, _) in t.folders() {
            by_name.entry(p.rsplit('/').next().unwrap_or_default().to_lowercase()).or_default().push(p);
        }
        Finder { t, by_name }
    }

    /// A file with one of these endings, or a folder.
    fn at(&self, path: &str, endings: &[&str]) -> Option<String> {
        if self.t.is_file(path) {
            return Some(path.into());
        }
        endings.iter().map(|e| format!("{path}{e}")).find(|p| self.t.is_file(p)).or_else(|| self.t.is_folder(path).then(|| path.to_string()))
    }

    /// The same from each folder that a file is in, the nearest first.
    fn above(&self, file: &str, way: &str, endings: &[&str]) -> Option<String> {
        let mut dir = up(file);
        for _ in 0..40 {
            if let Some(f) = self.at(&joined(dir, way), endings) {
                return Some(f);
            }
            if dir.is_empty() {
                return None;
            }
            dir = up(dir);
        }
        None
    }

    /// A folder whose path ends like this, however its parts are separated. The one that's nearest to the file.
    fn ending(&self, file: &str, way: &str) -> Option<String> {
        let way = way.to_lowercase();
        let last = way.rsplit('/').next()?;
        let near = |p: &str| p.bytes().zip(file.bytes()).take_while(|(a, b)| a == b).count();
        let fits = |p: &&&str| { let p = p.to_lowercase(); p == way || p.ends_with(&format!("/{way}")) };
        self.by_name.get(last)?.iter().take(5000).filter(fits).max_by_key(|p| (near(p), std::cmp::Reverse(p.len()))).map(|p| p.to_string())
    }
}

/// The file or folder of the repository that an import in a file leads to. Nothing if it's from elsewhere, or can't be told.
pub fn leads_to(f: &Finder, lang: Lang, file: &str, what: &str) -> Option<String> {
    let dir = up(file);
    match lang {
        Lang::Script | Lang::Dart => {
            const ENDINGS: [&str; 18] = [
                ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".mts", ".cts", ".vue", ".svelte", ".d.ts", ".json", ".dart", "/index.ts", "/index.tsx", "/index.js", "/index.jsx", "/index.vue",
            ];
            if what.starts_with('.') {
                let p = walked(dir, what)?;
                // TypeScript writes the ending of what comes of a file
                let bare = [".js", ".jsx", ".mjs"].iter().find_map(|e| p.strip_suffix(e));
                return f.at(&p, &ENDINGS).or_else(|| f.at(bare?, &ENDINGS));
            }
            if let Some(p) = ["@/", "~/", "$lib/"].iter().find_map(|a| what.strip_prefix(a)) {
                return f.above(file, &joined("src", p), &ENDINGS).or_else(|| f.above(file, p, &ENDINGS)).or_else(|| f.above(file, &joined("src/lib", p), &ENDINGS));
            }
            // the name of a package that's in the repository too
            let (scope, name) = what.strip_prefix('@').and_then(|w| w.split_once('/')).unwrap_or(("", what));
            let name = name.split('/').next()?;
            let own = |p: &str| f.t.is_file(&joined(p, "package.json"));
            f.at(what, &ENDINGS).filter(|_| what.contains('/')).or_else(|| f.by_name.get(&name.to_lowercase()).into_iter().flatten().find(|p| own(p) && (!scope.is_empty() || p.contains('/'))).map(|p| p.to_string()))
        }
        Lang::Python => {
            let dots = what.bytes().take_while(|b| *b == b'.').count();
            let way = what[dots..].replace('.', "/");
            if dots > 0 {
                let mut base = dir;
                for _ in 1..dots {
                    base = up(base);
                }
                // what's named after it can be something in a file
                return f.at(&joined(base, &way), &[".py", "/__init__.py"]).or_else(|| f.at(&joined(base, up(&way)), &[".py", "/__init__.py"]));
            }
            f.above(file, &way, &[".py", "/__init__.py"]).or_else(|| f.above(file, &joined("src", &way), &[".py", "/__init__.py"]))
        }
        Lang::Java => {
            let way = what.replace('.', "/");
            const ENDINGS: [&str; 4] = [".java", ".kt", ".scala", ".groovy"];
            // a class of the same module, one of another module, and then the package it's in
            let of_class = f.above(file, &way, &ENDINGS);
            of_class.or_else(|| {
                let folder = f.ending(file, up(&way)).filter(|_| way.matches('/').count() > 1)?;
                f.at(&joined(&folder, way.rsplit('/').next()?), &ENDINGS).or(Some(folder))
            }).or_else(|| f.ending(file, &way).filter(|_| way.contains('/')))
        }
        Lang::DotNet => {
            // `Shop.Domain.Orders` is `src/Shop.Domain/Orders`, or `src/Shop/Domain/Orders`
            let parts: Vec<&str> = what.split('.').collect();
            let want = what.to_lowercase();
            let last = parts.last()?.to_lowercase();
            let fits = |p: &&&str| { let p = p.to_lowercase().replace('/', "."); p == want || p.ends_with(&format!(".{want}")) };
            let whole = f.by_name.get(&want).and_then(|l| l.first());
            whole.or_else(|| f.by_name.get(&last).into_iter().flatten().filter(fits).min_by_key(|p| p.len())).or_else(|| {
                let dotted = f.by_name.iter().filter(|(n, _)| n.contains('.') && n.ends_with(&last)).flat_map(|n| n.1);
                dotted.filter(fits).min_by_key(|p| (p.len(), **p))
            }).map(|p| p.to_string())
        }
        Lang::Go => {
            // only what has the address of a module in front, as `net/http` comes with the language
            let (host, rest) = what.split_once('/')?;
            if !host.contains('.') {
                return f.t.is_folder(what).then(|| what.to_string());
            }
            let mut way = rest;
            loop {
                if f.t.is_folder(way) {
                    return Some(way.into());
                }
                way = way.split_once('/')?.1;
            }
        }
        Lang::Rust => {
            let mut p = what.split("::").peekable();
            let first = p.next()?;
            let top = |file: &str| { let i = file.rfind("src/").filter(|i| *i == 0 || file[..*i].ends_with('/'))?; Some(file[..i + 3].to_string()) };
            // a file that has others in it is the folder of the same name
            let stem = file.strip_suffix(".rs").unwrap_or(file);
            let own = if matches!(stem.rsplit('/').next(), Some("mod" | "lib" | "main")) { up(stem) } else { stem };
            let base = match first {
                "crate" => top(file)?,
                "self" => own.into(),
                "super" => {
                    let mut b = up(own);
                    while p.next_if_eq(&"super").is_some() {
                        b = up(b);
                    }
                    b.to_string()
                }
                "std" | "core" | "alloc" => return None,
                name => {
                    let folder = |n: &str| f.by_name.get(n).into_iter().flatten().find(|p| f.t.is_file(&joined(p, "Cargo.toml"))).map(|p| p.to_string());
                    let c = folder(name).or_else(|| folder(&name.replace('_', "-")))?;
                    joined(&c, "src")
                }
            };
            let mut best = None;
            let mut now = base.clone();
            for part in p {
                now = joined(&now, part);
                match f.at(&now, &[".rs", "/mod.rs"]) {
                    Some(x) => best = Some(x),
                    None => break,
                }
            }
            best.or_else(|| f.t.is_folder(&base).then_some(base))
        }
        Lang::Php => {
            if what.contains('/') || what.ends_with(".php") {
                return f.at(&walked(dir, what)?, &[]).or_else(|| f.above(file, what, &[]));
            }
            let way = what.replace('\\', "/");
            let rest = way.split_once('/').map_or(way.as_str(), |w| w.1);
            // the first part is the name of the whole, and stands for `src` or `app`
            [way.clone(), joined("src", rest), joined("app", rest), joined("lib", rest)].iter().find_map(|w| f.above(file, w, &[".php"]))
        }
        Lang::Ruby => {
            if what.starts_with('.') {
                return f.at(&walked(dir, what)?, &[".rb"]);
            }
            f.above(file, &joined("lib", what), &[".rb"]).or_else(|| f.above(file, what, &[".rb"]).filter(|_| what.contains('/')))
        }
        Lang::C => f.at(&walked(dir, what)?, &[]).filter(|p| f.t.is_file(p)).or_else(|| f.above(file, what, &[])).or_else(|| f.above(file, &joined("include", what), &[])),
        Lang::Swift => f.by_name.get(&what.to_lowercase()).into_iter().flatten().find(|p| up(p).ends_with("Sources")).map(|p| p.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(path: &str, text: &str) -> Vec<(String, usize)> {
        imports(Lang::of(path).unwrap(), text).into_iter().map(|i| (i.what, i.line)).collect()
    }

    fn said(path: &str, text: &str) -> Vec<String> {
        all(path, text).into_iter().map(|i| i.0).collect()
    }

    #[test]
    fn import_lines_of_the_usual_languages_are_found() {
        assert_eq!(all("a.ts", "import {\n  a,\n} from '../db/x';\n// import y from 'no'\nimport 'side';\nexport * from \"./z\";\nconst q = require('q'), r = await import('r');\nconst from = 'x';"),
            [("../db/x".into(), 3), ("side".into(), 5), ("./z".into(), 6), ("q".into(), 7), ("r".into(), 7)]);
        assert_eq!(said("a.py", "import os, app.db as d\nfrom app.web import x\nfrom . import one, two\nfrom ..core import y\n# import no"), ["os", "app.db", "app.web", ".one", ".two", "..core"]);
        assert_eq!(said("A.java", "package a.b;\nimport static org.junit.Assert.*;\nimport com.example.shop.db.Orders;\n * import no.no;"), ["org.junit.Assert", "com.example.shop.db.Orders"]);
        assert_eq!(said("a.go", "package a\nimport \"fmt\"\nimport (\n\t\"net/http\"\n\tdb \"example.com/shop/internal/db\" // the data\n)\nvar x = \"no\""), ["fmt", "net/http", "example.com/shop/internal/db"]);
        assert_eq!(said("a.rs", "use crate::db::Pool;\npub(crate) use super::x;\nuse std::{fmt, io};\nextern crate serde;"), ["crate::db::Pool", "super::x", "std", "serde"]);
        assert_eq!(said("A.cs", "using System;\nglobal using Shop.Domain;\nusing X = Shop.Db.Pool;\nusing (var a = b) {}"), ["System", "Shop.Domain", "Shop.Db.Pool"]);
        assert_eq!(said("a.php", "<?php\nuse App\\Db\\Pool;\nrequire_once __DIR__ . '/x.php';"), ["App\\Db\\Pool", "x.php"]);
        assert_eq!(said("a.rb", "require 'json'\nrequire_relative 'db/pool'"), ["json", "./db/pool"]);
        assert_eq!(said("a.c", "#include <stdio.h>\n#include \"db/pool.h\""), ["stdio.h", "db/pool.h"]);
        assert_eq!(Lang::of("a.txt"), None);
    }

    #[test]
    fn imports_lead_to_files_of_the_repository() {
        let t = Tree::new([
            "web/src/ui/page.ts", "web/src/db/x.ts", "web/src/core/index.ts", "libs/kit/package.json", "libs/kit/index.ts", "py/app/web/a.py", "py/app/db/__init__.py", "py/app/core.py",
            "java/a/src/main/java/com/example/shop/web/A.java", "java/b/src/main/java/com/example/shop/db/Orders.java", "internal/db/pool.go", "cmd/api/main.go", "http/x.go",
            "rs/src/lib.rs", "rs/src/db/mod.rs", "rs/src/db/pool.rs", "rs/src/web.rs", "rs/Cargo.toml", "crates/my-kit/Cargo.toml", "crates/my-kit/src/lib.rs", "cs/Shop.Domain/Orders/Order.cs",
            "cs/Shop.Web/A.cs", "php/src/Db/Pool.php", "php/src/Web/A.php", "rb/lib/db/pool.rb", "rb/lib/a.rb", "c/a.c", "c/include/db.h",
        ].map(Into::into).to_vec());
        let f = Finder::new(&t);
        for (file, what, to) in [
            ("web/src/ui/page.ts", "../db/x", Some("web/src/db/x.ts")),
            ("web/src/ui/page.ts", "../db/x.js", Some("web/src/db/x.ts")),
            ("web/src/ui/page.ts", "@/core", Some("web/src/core/index.ts")),
            ("web/src/ui/page.ts", "@example/kit", Some("libs/kit")),
            ("web/src/ui/page.ts", "react", None),
            ("web/src/ui/page.ts", "../../../../../x", None),
            ("py/app/web/a.py", "app.db", Some("py/app/db/__init__.py")),
            ("py/app/web/a.py", "..core", Some("py/app/core.py")),
            ("py/app/web/a.py", "os", None),
            ("java/a/src/main/java/com/example/shop/web/A.java", "com.example.shop.db.Orders", Some("java/b/src/main/java/com/example/shop/db/Orders.java")),
            ("cmd/api/main.go", "example.com/shop/internal/db", Some("internal/db")),
            ("cmd/api/main.go", "net/http", None),
            ("rs/src/web.rs", "crate::db::pool::Pool", Some("rs/src/db/pool.rs")),
            ("rs/src/web.rs", "super::db", Some("rs/src/db/mod.rs")),
            ("rs/src/web.rs", "my_kit::x", Some("crates/my-kit/src")),
            ("rs/src/web.rs", "std::fmt", None),
            ("cs/Shop.Web/A.cs", "Shop.Domain.Orders", Some("cs/Shop.Domain/Orders")),
            ("php/src/Web/A.php", "App\\Db\\Pool", Some("php/src/Db/Pool.php")),
            ("rb/lib/a.rb", "./db/pool", Some("rb/lib/db/pool.rb")),
            ("c/a.c", "db.h", Some("c/include/db.h")),
        ] {
            let got = leads_to(&f, Lang::of(file).unwrap(), file, what);
            // the ending of an index is of no concern
            assert_eq!(got.as_deref(), to, "{what} in {file}");
        }
    }
}
