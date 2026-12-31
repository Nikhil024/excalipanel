//! Writes YAML that's short and that people like to read: no quotes where none are needed, and short lists in one line.

/// A value to be written.
#[derive(Clone, Debug, PartialEq)]
pub enum Y {
    Text(String),
    /// Numbers, yes and no, as they are.
    Plain(String),
    List(Vec<Y>),
    Map(Vec<(String, Y)>),
    /// Nothing behind the name.
    Nothing,
}

/// How long a line can get with a list in it.
const WIDE: usize = 110;

impl Y {
    pub fn text(s: impl Into<String>) -> Y {
        Y::Text(s.into())
    }

    pub fn number(n: f64) -> Y {
        Y::Plain(if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", n as i64) } else { format!("{n}") })
    }

    fn is_short(&self) -> bool {
        match self {
            Y::Text(s) => !s.contains('\n') && s.chars().count() < 60,
            Y::Plain(_) | Y::Nothing => true,
            _ => false,
        }
    }

    /// In one line, if that's how it's best.
    fn line(&self, room: usize) -> Option<String> {
        let s = match self {
            Y::Text(s) if s.contains('\n') => return None,
            Y::Text(s) => return Some(scalar(s, false)),
            Y::Plain(s) => return Some(s.clone()),
            Y::Nothing => return Some(String::new()),
            Y::List(l) if l.is_empty() => return Some("[]".into()),
            Y::Map(m) if m.is_empty() => return Some("{}".into()),
            Y::List(l) if l.iter().all(Y::is_short) => format!("[{}]", l.iter().map(Y::within).collect::<Vec<_>>().join(", ")),
            _ => return None,
        };
        (s.chars().count() <= room).then_some(s)
    }

    /// Between brackets.
    fn within(&self) -> String {
        match self {
            Y::Text(s) => scalar(s, true),
            Y::Plain(s) => s.clone(),
            Y::Nothing => "null".into(),
            Y::List(l) => format!("[{}]", l.iter().map(Y::within).collect::<Vec<_>>().join(", ")),
            Y::Map(m) => format!("{{ {} }}", m.iter().map(|(k, v)| format!("{}: {}", scalar(k, true), v.within())).collect::<Vec<_>>().join(", ")),
        }
    }

    /// Whether a map fits in one line with its brackets, which is only so for small ones in lists.
    fn small(&self) -> Option<String> {
        match self {
            Y::Map(m) if m.len() > 1 && m.iter().all(|(_, v)| v.is_short() || matches!(v, Y::List(l) if l.iter().all(Y::is_short))) => Some(self.within()).filter(|s| s.chars().count() <= WIDE - 10),
            _ => None,
        }
    }

    fn write(&self, deep: usize, out: &mut String) {
        let pad = "  ".repeat(deep);
        let room = WIDE.saturating_sub(deep * 2);
        match self {
            Y::Map(m) => {
                for (k, v) in m {
                    *out += &format!("{pad}{}:", scalar(k, false));
                    v.behind(deep, room.saturating_sub(k.chars().count() + 2), out);
                }
            }
            Y::List(l) => {
                for v in l {
                    if let Some(s) = v.small() {
                        *out += &format!("{pad}- {s}\n");
                    } else if let Y::Map(m) = v
                        && !m.is_empty()
                    {
                        // the first line of it goes behind the dash
                        let mut inner = String::new();
                        v.write(deep + 1, &mut inner);
                        *out += &format!("{pad}- {}", &inner[(deep + 1) * 2..]);
                    } else {
                        *out += &format!("{pad}-");
                        v.behind(deep, room, out);
                    }
                }
            }
            v => *out += &format!("{pad}{}\n", v.within()),
        }
    }

    /// What stands behind a name or a dash.
    fn behind(&self, deep: usize, room: usize, out: &mut String) {
        if let Some(s) = self.line(room) {
            *out += if s.is_empty() { "" } else { " " };
            *out += &s;
            out.push('\n');
        } else if let Y::Text(s) = self {
            match block(s) {
                Some(mark) => {
                    *out += &format!(" {mark}\n");
                    let pad = "  ".repeat(deep + 1);
                    let lines = s.strip_suffix('\n').unwrap_or(s);
                    lines.split('\n').for_each(|l| if l.is_empty() { out.push('\n') } else { *out += &format!("{pad}{l}\n") });
                }
                None => *out += &format!(" {}\n", quoted(s)),
            }
        } else {
            out.push('\n');
            self.write(deep + 1, out);
        }
    }
}

impl std::fmt::Display for Y {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut out = String::new();
        self.write(0, &mut out);
        f.write_str(&out)
    }
}

/// Signs that are taken for the end of a line or for nothing by some, or can't be in a file.
fn is_odd(c: char) -> bool {
    c.is_control() && c != '\n' || matches!(c, '\u{85}' | '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}')
}

/// How a text of several lines can be written as it is, if it can.
fn block(s: &str) -> Option<&'static str> {
    let first = s.split('\n').next().unwrap_or_default();
    let fine = !s.chars().any(is_odd) && !first.is_empty() && !first.starts_with([' ', '\t']) && !s.ends_with("\n\n") && !s.split('\n').any(|l| l.trim_matches(' ').is_empty() && !l.is_empty() || l.starts_with('\t'));
    fine.then_some(if s.ends_with('\n') { "|" } else { "|-" })
}

fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            '\t' => out += "\\t",
            '\r' => out += "\\r",
            c if is_odd(c) => out += &format!("\\u{:04X}", c as u32),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// One line of text, with quotes if it could be taken for anything else.
fn scalar(s: &str, within: bool) -> String {
    let words = ["true", "false", "yes", "no", "on", "off", "null", "y", "n", "nan", "inf", "~"];
    let first = s.chars().next();
    let starts = first.is_some_and(|c| c.is_alphabetic() || c.is_ascii_digit() || matches!(c, '/' | '(' | '_' | '.' | '$' | '+' | '^' | '<'));
    let number = first.is_some_and(|c| c.is_ascii_digit() || matches!(c, '.' | '+')) && s.chars().all(|c| c.is_ascii_hexdigit() || matches!(c, '.' | '_' | ':' | '-' | '+' | 'x' | 'o' | 'T' | 'Z' | ' '));
    let fine = starts && !number && !s.ends_with([' ', ':']) && !s.contains(": ") && !s.contains(" #") && !s.chars().any(|c| is_odd(c) || c == '\n' || c == '\t') && !words.contains(&s.to_lowercase().as_str())
        && !s.starts_with("<<") && !(within && s.contains([',', '[', ']', '{', '}', ':']));
    if fine { s.into() } else { quoted(s) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::architecture::import::parse_as;
    use serde_json::{Value, json};

    fn back(y: &Y) -> Value {
        parse_as(&y.to_string(), false, false).unwrap_or_else(|e| panic!("{e:?}\n{y}")).0
    }

    #[test]
    fn what_is_written_is_read_as_the_same() {
        let texts = [
            "plain", "with: colon", "a #b", "- dash", " lead", "trail ", "yes", "No", "1.10", "2026-12-31", "null", "~", "", "a\nb", "a\nb\n", "a\n\n b\n\n", "\ttab", "a\n\tb", "ä → ü", "\"q\" 'q'", "back\\slash",
            "{x}", "[x]", "a, b", "&a", "*a", "!a", "%a", "@a", "`a`", "|", ">", "a:", ":a", "?", "? a", "x\u{85}y", "x\u{2028}y", "\u{feff}x", "x\ry", "x\r\ny", "<<", "key: |", "a\n  \nb", "#", "#id", "a -> b: c", "0x1F", "1e5", "=", "\u{7}",
        ];
        for t in texts {
            for y in [
                Y::Map(vec![("k".into(), Y::text(t))]), Y::Map(vec![("k".into(), Y::List(vec![Y::text(t), Y::text("b")]))]), Y::Map(vec![("k".into(), Y::List(vec![Y::Map(vec![("a".into(), Y::text(t)), ("b".into(), Y::text(t))])]))]),
                Y::Map(vec![("k".into(), Y::Map(vec![("in".into(), Y::text(t)), ("z".into(), Y::text("z"))]))]),
            ] {
                fn plain(y: &Y) -> Value {
                    match y {
                        Y::Text(s) => json!(s),
                        Y::Plain(s) => json!(s),
                        Y::Nothing => Value::Null,
                        Y::List(l) => l.iter().map(plain).collect(),
                        Y::Map(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), plain(v))).collect()),
                    }
                }
                assert_eq!(back(&y), plain(&y), "{t:?}:\n{y}");
            }
            // and as a name
            if !t.is_empty() {
                assert_eq!(back(&Y::Map(vec![(t.to_string(), Y::text("v"))])), json!({ t: "v" }), "{t:?}");
            }
        }
    }

    #[test]
    fn it_is_short_where_it_can_be() {
        let y = Y::Map(vec![
            ("systems".into(), Y::Map(vec![("Shop".into(), Y::Map(vec![("technologies".into(), Y::List(vec![Y::text("Go"), Y::text("Node.js")])), ("external".into(), Y::Plain("true".into()))])), ("Bank".into(), Y::Nothing)])),
            ("links".into(), Y::List(vec![Y::Map(vec![("a".into(), Y::text("b"))]), Y::Map(vec![("a".into(), Y::text("b")), ("c".into(), Y::number(2.5))])])),
        ]);
        assert_eq!(y.to_string(), "systems:\n  Shop:\n    technologies: [Go, Node.js]\n    external: true\n  Bank:\nlinks:\n  - a: b\n  - { a: b, c: 2.5 }\n");
    }
}
