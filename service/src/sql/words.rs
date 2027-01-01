//! Turns what's written for SQLite into what Postgres takes. It goes by words and never by letters, so nothing within quotes is ever touched, and
//! what it doesn't know how to turn is an error instead of a guess. Nothing that anybody typed is in here: that's only ever put in as a value.

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// A name, a keyword or a number.
    Word,
    /// Something in quotes, whole.
    Quoted,
    /// `?` or `?1`, already as `$1`.
    Value,
    Sign,
}

#[derive(Clone, Debug)]
struct Token {
    kind: Kind,
    text: String,
    /// Whether there's room before it.
    room: bool,
}

type Said<T> = std::result::Result<T, String>;

fn token(text: impl Into<String>) -> Token {
    Token { kind: Kind::Sign, text: text.into(), room: true }
}

fn tokens(sql: &str) -> Said<Vec<Token>> {
    const LONG: [&str; 9] = ["->>", "->", "||", "<=", ">=", "<>", "!=", "==", "::"];
    let (mut out, mut rest, mut room, mut last): (Vec<Token>, _, _, usize) = (vec![], sql, false, 0);
    while let Some(c) = rest.chars().next() {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let (kind, n) = if c.is_whitespace() {
            (rest, room) = (&rest[c.len_utf8()..], true);
            continue;
        } else if rest.starts_with("--") || rest.starts_with("/*") {
            return Err("there's a remark in it".into());
        } else if c == '\'' || c == '"' {
            let mut at = 1;
            loop {
                at += rest[at..].find(c).ok_or("a quote doesn't end")? + 1;
                if !rest[at..].starts_with(c) {
                    break;
                }
                // two of them are one within quotes
                at += 1;
            }
            (Kind::Quoted, at)
        } else if c == '?' {
            (Kind::Value, 1 + rest[1..].find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len() - 1))
        } else if word(c) {
            (Kind::Word, rest.find(|c| !word(c)).unwrap_or(rest.len()))
        } else {
            (Kind::Sign, LONG.iter().find(|l| rest.starts_with(**l)).map_or(c.len_utf8(), |l| l.len()))
        };
        let mut text = rest[..n].to_string();
        if kind == Kind::Value {
            // one without a number is the one after the highest so far
            let i = if n == 1 { last + 1 } else { text[1..].parse().map_err(|_| "a value has no number")? };
            last = last.max(i);
            text = format!("${i}");
        }
        out.push(Token { kind, text, room });
        (rest, room) = (&rest[n..], false);
    }
    Ok(out)
}

fn together(all: &[Token]) -> String {
    let mut out = String::new();
    for t in all {
        if t.room && !out.is_empty() {
            out.push(' ');
        }
        out += &t.text;
    }
    out
}

impl Token {
    fn is(&self, word: &str) -> bool {
        self.kind != Kind::Quoted && self.text.eq_ignore_ascii_case(word)
    }
}

/// Whether some words are there one after the other.
fn says(all: &[Token], at: usize, words: &[&str]) -> bool {
    all.len() >= at + words.len() && words.iter().zip(&all[at..]).all(|(w, t)| t.is(w))
}

/// Where a bracket ends, and how many commas are right within it.
fn ends(all: &[Token], open: usize) -> Said<(usize, usize)> {
    let (mut deep, mut commas) = (0, 0);
    for (i, t) in all.iter().enumerate().skip(open) {
        match t.text.as_str() {
            _ if t.kind != Kind::Sign => {}
            "(" => deep += 1,
            ")" if deep == 1 => return Ok((i, commas)),
            ")" => deep -= 1,
            "," if deep == 1 => commas += 1,
            _ => {}
        }
    }
    Err("a bracket doesn't end".into())
}

/// Where a column such as `u.name`, or a value, begins that ends right before something.
fn begins(all: &[Token], end: usize) -> Said<usize> {
    let mut at = end.checked_sub(1).filter(|i| matches!(all[*i].kind, Kind::Word | Kind::Value)).ok_or("only a column or a value can be before that")?;
    while at >= 2 && all[at - 1].text == "." {
        at -= 2;
    }
    Ok(at)
}

/// Columns here whose names mean something to Postgres.
const TAKEN: [&str; 1] = ["user"];

/// Turns one statement, and tells whether it changes something.
/// Values that aren't there are said right here, as nobody could tell what kind of nothing they are. `missing` says which.
pub(super) fn query(sql: &str, missing: &[bool]) -> Said<(String, bool)> {
    let mut all = tokens(sql)?;
    for t in all.iter_mut().filter(|t| t.kind == Kind::Value) {
        if t.text[1..].parse::<usize>().is_ok_and(|n| missing.get(n - 1) == Some(&true)) {
            t.text = "NULL".into();
        }
    }
    let changes = !["SELECT", "WITH"].iter().any(|w| says(&all, 0, &[w])) || all.iter().any(|t| t.is("RETURNING"));
    Ok((together(&turned(all)?), changes))
}

fn turned(mut all: Vec<Token>) -> Said<Vec<Token>> {
    let mut i = 0;
    let mut ignore = false;
    while i < all.len() {
        let t = all[i].clone();
        if t.kind == Kind::Word && TAKEN.iter().any(|w| t.is(w)) {
            all[i].text = format!("\"{}\"", t.text);
        } else if says(&all, i, &["INSERT", "OR", "IGNORE"]) {
            all.drain(i + 1..i + 3);
            ignore = true;
        } else if t.is("OR") && ["REPLACE", "IGNORE", "ABORT", "FAIL", "ROLLBACK"].iter().any(|w| says(&all, i + 1, &[w])) && !says(&all, i + 2, &["."]) {
            return Err("say ON CONFLICT instead of OR".into());
        } else if says(&all, i, &["ON", "CONFLICT", "DO", "UPDATE"]) {
            return Err("say which columns ON CONFLICT is about".into());
        } else if t.is("LIKE") {
            // that of SQLite doesn't care about large and small letters
            all[i].text = "ILIKE".into();
        } else if t.is("GLOB") {
            return Err("GLOB is only in SQLite".into());
        } else if t.is("==") {
            all[i].text = "=".into();
        } else if t.is("IS") && all.get(i + 1).is_some_and(|t| t.kind == Kind::Value) {
            all[i].text = "IS NOT DISTINCT FROM".into();
        } else if says(&all, i, &["COLLATE", "NOCASE"]) {
            let from = begins(&all, i)?;
            // it counts for both sides
            let other = if from > 0 && all[from - 1].is("=") { Some(begins(&all, from - 1)?) } else { None };
            all.drain(i..i + 2);
            small(&mut all, from, i);
            i += 2;
            if let Some(o) = other {
                small(&mut all, o, from - 1);
                i += 2;
            }
            continue;
        } else if (t.is("max") || t.is("min")) && says(&all, i + 1, &["("]) {
            if ends(&all, i + 1)?.1 > 0 {
                all[i].text = if t.is("max") { "GREATEST" } else { "LEAST" }.into();
            }
        } else if t.kind == Kind::Sign && matches!(t.text.as_str(), "->" | "->>") {
            // a column with JSON is text here
            let from = begins(&all, i)?;
            let field = all.get(i + 1).filter(|t| t.kind == Kind::Quoted).ok_or("only a name in quotes can be after that")?.clone();
            let end = if t.text == "->" { ")::text" } else { ")" };
            all.splice(i..i + 2, [token("::json"), Token { text: t.text, ..token("") }, field, Token { room: false, ..token(end) }]);
            all[i].room = false;
            all[from].text.insert(0, '(');
            i += 4;
            continue;
        } else if t.is("char") && says(&all, i + 1, &["("]) {
            all[i].text = "chr".into();
        } else if t.is("group_concat") {
            let (end, _) = ends(&all, i + 1)?;
            all[i].text = "string_agg".into();
            all[end].text = ", ',')".into();
        } else if t.is("x") && all.get(i + 1).is_some_and(|t| t.kind == Kind::Quoted && !t.room) {
            // bytes, two letters for each
            let b = all.remove(i + 1).text;
            all[i].text = format!("'\\x{}'::BYTEA", b.trim_matches('\''));
        } else if t.is("json_each") {
            let (end, _) = ends(&all, i + 1)?;
            let name = all.get(end + 1).filter(|t| t.kind == Kind::Word).ok_or("json_each needs a name")?.text.clone();
            all[i].text = "json_array_elements_text".into();
            all[end].text = format!("::json) AS {name}(value)");
            all.remove(end + 1);
        }
        i += 1;
    }
    if ignore {
        let at = all.iter().position(|t| t.is("RETURNING")).unwrap_or(all.len());
        all.insert(at, token("ON CONFLICT DO NOTHING"));
    }
    Ok(all)
}

/// Has small letters be made of something. What's put in goes by the same rules as what's kept: only those from A to Z.
fn small(all: &mut Vec<Token>, from: usize, to: usize) {
    let end = if all[from].kind == Kind::Value { " COLLATE \"C\")" } else { ")" };
    all.insert(to, Token { room: false, ..token(end) });
    all[from].room = false;
    all.insert(from, token("lower("));
}

/// Turns a step of the tables: each statement of it by itself. A table gets a column for the order that things were put in, as each has with SQLite.
pub(crate) fn schema(step: &str) -> Said<Vec<String>> {
    let all = tokens(step)?;
    let (mut out, mut one, mut within) = (vec![], vec![], false);
    for t in all {
        match t.text.as_str() {
            ";" if !within => out.push(std::mem::take(&mut one)),
            _ => {
                within = (within || t.is("BEGIN")) && !t.is("END");
                one.push(t);
            }
        }
    }
    if within {
        return Err("a trigger doesn't end".into());
    }
    out.push(one);
    out.into_iter().filter(|s| !s.is_empty()).map(statement).collect()
}

fn statement(mut all: Vec<Token>) -> Said<String> {
    if !["CREATE", "ALTER"].iter().any(|w| says(&all, 0, &[w])) {
        return Ok(together(&turned(all)?));
    }
    if says(&all, 0, &["CREATE", "TRIGGER"]) {
        let says = |at, w: &[&str]| says(&all, at, w);
        let fine = all.len() == 17 && says(3, &["BEFORE"]) && says(5, &["ON"]) && says(7, &["BEGIN", "SELECT", "RAISE", "(", "ABORT", ","]) && all[13].kind == Kind::Quoted && says(14, &[")", ";", "END"]);
        return if fine {
            Ok(format!("CREATE TRIGGER \"{}\" BEFORE {} ON {} FOR EACH ROW EXECUTE FUNCTION excalipanel_stays({})", all[2].text, all[4].text, all[6].text, all[13].text))
        } else {
            Err("a trigger can only say that something stays as it is".into())
        };
    }
    let (table, view) = (says(&all, 0, &["CREATE", "TABLE"]), says(&all, 0, &["CREATE", "VIEW"]));
    if view {
        // what's true is a number to SQLite, and to whoever asks
        let mut all = turned(all)?;
        for i in (0..all.len()).filter(|i| all[*i].is("EXISTS")).collect::<Vec<_>>() {
            let (end, _) = ends(&all, i + 1)?;
            if says(&all, end + 1, &["AS"]) {
                all[end].text = ")::INT".into();
            }
        }
        return Ok(together(&all));
    }
    let mut own = false;
    let mut i = 0;
    while i < all.len() {
        if says(&all, i, &["INTEGER", "PRIMARY", "KEY"]) {
            own = true;
            all[i].text = "BIGINT GENERATED BY DEFAULT AS IDENTITY".into();
            if says(&all, i + 3, &["AUTOINCREMENT"]) {
                all.remove(i + 3);
            }
        } else if all[i].is("INTEGER") {
            all[i].text = "BIGINT".into();
        } else if all[i].is("BLOB") {
            all[i].text = "BYTEA".into();
        } else if all[i].is("REAL") {
            all[i].text = "DOUBLE PRECISION".into();
        } else if all[i].is("TEXT") && i > 0 && all[i - 1].kind != Kind::Sign {
            // in the order of the bytes, as SQLite has it, whatever the database goes by
            all[i].text = "TEXT COLLATE \"C\"".into();
        }
        i += 1;
    }
    if table {
        let last = all.pop().filter(|t| t.is("STRICT")).ok_or("a table has to be STRICT")?;
        if !own {
            let end = all.iter().rposition(|t| t.is(")")).ok_or("a table has no columns")?;
            all.insert(end, Token { text: ", rowid BIGINT GENERATED BY DEFAULT AS IDENTITY".into(), room: false, ..last });
        }
    }
    Ok(together(&turned(all)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn turns(from: &str, to: &str) {
        assert_eq!(query(from, &[]).map(|q| q.0).as_deref(), Ok(to), "{from}");
    }

    #[test]
    fn values_get_their_numbers() {
        turns("SELECT a FROM t WHERE b = ? AND c = ?", "SELECT a FROM t WHERE b = $1 AND c = $2");
        turns("SELECT ?2, ?1, ?, '?', '$1', 'it''s ?', \"?\"", "SELECT $2, $1, $3, '?', '$1', 'it''s ?', \"?\"");
    }

    #[test]
    fn what_is_missing_is_said() {
        assert_eq!(query("SELECT 1 WHERE ?1 IS NULL OR a = ?1 AND b = ?2", &[true, false]).unwrap().0, "SELECT 1 WHERE NULL IS NULL OR a = NULL AND b = $2");
    }

    #[test]
    fn what_is_in_quotes_stays() {
        turns("SELECT 'user LIKE ? COLLATE NOCASE max(1, 2)' FROM t", "SELECT 'user LIKE ? COLLATE NOCASE max(1, 2)' FROM t");
        turns("SELECT u.user, users.id FROM users", "SELECT u.\"user\", users.id FROM users");
        for bad in ["SELECT 'a", "SELECT 1 -- all", "SELECT /* */ 1", "SELECT max(1, 2"] {
            assert!(query(bad, &[]).is_err(), "{bad}");
        }
    }

    #[test]
    fn what_only_one_of_them_has() {
        turns("INSERT OR IGNORE INTO t (a) VALUES (?) RETURNING a", "INSERT INTO t (a) VALUES ($1) ON CONFLICT DO NOTHING RETURNING a");
        turns("INSERT OR IGNORE INTO t (a) SELECT b FROM c", "INSERT INTO t (a) SELECT b FROM c ON CONFLICT DO NOTHING");
        turns("SELECT max(a), max(b, coalesce(c, 0)), min(d + 1) FROM t", "SELECT max(a), GREATEST(b, coalesce(c, 0)), min(d + 1) FROM t");
        turns("SELECT a FROM t ORDER BY t.a COLLATE NOCASE, id", "SELECT a FROM t ORDER BY lower(t.a), id");
        turns("SELECT a FROM t WHERE u.a = ?2 COLLATE NOCASE AND b = 1", "SELECT a FROM t WHERE lower(u.a) = lower($2 COLLATE \"C\") AND b = 1");
        turns("SELECT a ->> 'b' FROM t WHERE t.a -> 'c' = 'true'", "SELECT (a::json ->> 'b') FROM t WHERE (t.a::json -> 'c')::text = 'true'");
        turns("SELECT 1 FROM s, json_each(s.list) r WHERE r.value = ?", "SELECT 1 FROM s, json_array_elements_text(s.list::json) AS r(value) WHERE r.value = $1");
        turns("SELECT group_concat(a || b), char(10), x'00fF' FROM t", "SELECT string_agg(a || b, ','), chr(10), '\\x00fF'::BYTEA FROM t");
        turns("SELECT a FROM t WHERE a IS ? AND b IS NULL AND c NOT LIKE 'x%'", "SELECT a FROM t WHERE a IS NOT DISTINCT FROM $1 AND b IS NULL AND c NOT ILIKE 'x%'");
        for bad in ["INSERT OR REPLACE INTO t (a) VALUES (1)", "UPDATE OR IGNORE t SET a = 1", "INSERT INTO t (a) VALUES (1) ON CONFLICT DO UPDATE SET a = 2", "SELECT a FROM t WHERE a GLOB 'b*'", "SELECT (a || b) COLLATE NOCASE FROM t"] {
            assert!(query(bad, &[]).is_err(), "{bad}");
        }
    }

    #[test]
    fn tables() {
        let all = schema("CREATE TABLE t (id TEXT PRIMARY KEY, user TEXT NOT NULL DEFAULT 'INTEGER', text TEXT, n INTEGER, b BLOB) STRICT;
            CREATE TRIGGER stays BEFORE UPDATE ON t BEGIN SELECT RAISE(ABORT, 'it; stays'); END; ALTER TABLE t ADD COLUMN c INTEGER NOT NULL DEFAULT 0;
            CREATE TABLE n (n INTEGER PRIMARY KEY AUTOINCREMENT) STRICT;").unwrap();
        assert_eq!(all, [
            "CREATE TABLE t (id TEXT COLLATE \"C\" PRIMARY KEY, \"user\" TEXT COLLATE \"C\" NOT NULL DEFAULT 'INTEGER', text TEXT COLLATE \"C\", n BIGINT, b BYTEA, rowid BIGINT GENERATED BY DEFAULT AS IDENTITY)",
            "CREATE TRIGGER \"stays\" BEFORE UPDATE ON t FOR EACH ROW EXECUTE FUNCTION excalipanel_stays('it; stays')",
            "ALTER TABLE t ADD COLUMN c BIGINT NOT NULL DEFAULT 0",
            "CREATE TABLE n (n BIGINT GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY)",
        ]);
        assert!(schema("CREATE TABLE t (a TEXT);").is_err());
        assert!(schema("CREATE TRIGGER t AFTER INSERT ON t BEGIN DELETE FROM t; END;").is_err());
    }
}
