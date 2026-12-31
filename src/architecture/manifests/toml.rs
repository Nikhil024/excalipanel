//! As much of TOML as the files of projects need: tables, keys, texts, lists and tables in one line. What can't be read is passed
//! over to the next line, as one odd line says nothing about the others.

/// How deep lists and tables can be in each other.
const DEEP: usize = 20;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    List(Vec<Value>),
    Table(Vec<(Vec<String>, Value)>),
    /// A number, a date, or yes and no.
    Other(String),
}

impl Value {
    pub fn text(&self) -> Option<&str> {
        if let Value::Text(s) = self { Some(s) } else { None }
    }

    /// What's under a name, for a table.
    pub fn get(&self, name: &str) -> Option<&Value> {
        if let Value::Table(l) = self { l.iter().find(|(k, _)| k.len() == 1 && k[0] == name).map(|e| &e.1) } else { None }
    }
}

struct Reader<'a> {
    s: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.get(self.at).copied()
    }

    fn starts(&self, w: &str) -> bool {
        self.s[self.at.min(self.s.len())..].starts_with(w.as_bytes())
    }

    fn blanks(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.at += 1;
        }
    }

    /// Also goes over lines and what's said about them.
    fn space(&mut self) {
        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\n' | b'\r') => self.at += 1,
                Some(b'#') => self.line(),
                _ => return,
            }
        }
    }

    fn line(&mut self) {
        while self.peek().is_some_and(|c| c != b'\n') {
            self.at += 1;
        }
    }

    fn text(&mut self) -> Option<String> {
        let q = self.peek().filter(|c| matches!(c, b'"' | b'\''))?;
        let long = [q; 3];
        let end: &[u8] = if self.s[self.at..].starts_with(&long) { &long } else { &long[..1] };
        self.at += end.len();
        let mut out: Vec<u8> = vec![];
        loop {
            let rest = &self.s[self.at.min(self.s.len())..];
            if rest.starts_with(end) {
                self.at += end.len();
                return Some(String::from_utf8_lossy(&out).into_owned());
            }
            match self.peek()? {
                b'\n' if end.len() == 1 => return None,
                b'\\' if q == b'"' => {
                    let c = *self.s.get(self.at + 1)?;
                    out.push(match c {
                        b'n' => b'\n',
                        b't' => b'\t',
                        c => c,
                    });
                    self.at += 2;
                }
                c => {
                    out.push(c);
                    self.at += 1;
                }
            }
        }
    }

    fn key(&mut self) -> Option<Vec<String>> {
        let mut out = vec![];
        loop {
            self.blanks();
            out.push(match self.peek()? {
                b'"' | b'\'' => self.text()?,
                _ => {
                    let from = self.at;
                    while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-')) {
                        self.at += 1;
                    }
                    (self.at > from).then(|| String::from_utf8_lossy(&self.s[from..self.at]).into_owned())?
                }
            });
            self.blanks();
            if self.peek() != Some(b'.') {
                return Some(out);
            }
            self.at += 1;
        }
    }

    fn value(&mut self, deep: usize) -> Option<Value> {
        if deep > DEEP {
            return None;
        }
        self.blanks();
        match self.peek()? {
            b'"' | b'\'' => self.text().map(Value::Text),
            b'[' => {
                self.at += 1;
                let mut out = vec![];
                loop {
                    self.space();
                    match self.peek()? {
                        b']' => {
                            self.at += 1;
                            return Some(Value::List(out));
                        }
                        b',' => self.at += 1,
                        _ => out.push(self.value(deep + 1)?),
                    }
                }
            }
            b'{' => {
                self.at += 1;
                let mut out = vec![];
                loop {
                    self.space();
                    match self.peek()? {
                        b'}' => {
                            self.at += 1;
                            return Some(Value::Table(out));
                        }
                        b',' => self.at += 1,
                        _ => {
                            let k = self.key()?;
                            (self.peek()? == b'=').then(|| self.at += 1)?;
                            out.push((k, self.value(deep + 1)?));
                        }
                    }
                }
            }
            _ => {
                let from = self.at;
                while self.peek().is_some_and(|c| !matches!(c, b',' | b']' | b'}' | b'#' | b'\n' | b'\r')) {
                    self.at += 1;
                }
                let s = String::from_utf8_lossy(&self.s[from..self.at]).trim().to_string();
                (!s.is_empty()).then_some(Value::Other(s))
            }
        }
    }
}

/// Whether names are as long as somebody would write them. The one of a table is kept with each of its values, so a very long
/// one would take far more room than the file.
fn is_usual(k: &[String]) -> bool {
    k.len() <= 20 && k.iter().map(String::len).sum::<usize>() <= 400
}

/// Each value with the whole way to it: the names of its table, and then its own. What has an endless name is left out.
pub fn read(text: &str) -> Vec<(Vec<String>, Value)> {
    let mut r = Reader { s: text.as_bytes(), at: 0 };
    let mut out = vec![];
    let mut table: Option<Vec<String>> = Some(vec![]);
    loop {
        r.space();
        let Some(c) = r.peek() else { return out };
        if c == b'[' {
            r.at += if r.starts("[[") { 2 } else { 1 };
            table = Some(r.key().unwrap_or_default()).filter(|k| is_usual(k));
        } else if let Some(k) = r.key()
            && r.peek() == Some(b'=')
        {
            r.at += 1;
            if let Some(v) = r.value(0)
                && let Some(table) = &table
            {
                out.push((table.iter().cloned().chain(k).collect(), v));
            }
        }
        r.line();
        // whatever it was, it goes on
        r.at += 1;
    }
}

#[test]
fn tables_and_lists_are_read() {
    let all = read("a = 'x' # said\n[b.\"c.d\"]\ne = [\"1\", # one\n '2',\n]\nf.g = { v = \"3\", w.x = true }\nodd line\nh = \"\"\"two\nlines\"\"\"\n");
    let name = |k: &[&str]| k.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let text = |s: &str| Value::Text(s.into());
    assert_eq!(all[0], (name(&["a"]), text("x")));
    assert_eq!(all[1], (name(&["b", "c.d", "e"]), Value::List(vec![text("1"), text("2")])));
    assert_eq!(all[2].0, name(&["b", "c.d", "f", "g"]));
    assert_eq!(all[2].1.get("v"), Some(&text("3")));
    assert_eq!(all[3], (name(&["b", "c.d", "h"]), text("two\nlines")));
    // what's cut off anywhere does no harm
    let s = "[a]\nb = [{ c = \"d\\\"\" }, 'e', [1, 2]]\n[[f]]\ng = '''h'''\n";
    (0..=s.len()).for_each(|i| drop(read(&s[..i])));
    drop(read(&"a=[".repeat(5000)));
    // of a table with an endless name only what's after it is there
    assert_eq!(read(&format!("[{}x]\nb = 1\n[c]\nd = 2\n", "a.".repeat(5000))).len(), 1);
    assert_eq!(read(&format!("[{}]\nb = 1\n", "a".repeat(5000))).len(), 0);
}
