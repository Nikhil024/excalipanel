//! How things are written for people.

use excalidraw_rs::architecture::history::{self, kind_id};
use excalidraw_rs::architecture::{Action, ChangeSet, Command, FieldChange, Import, Issue, Model, ObjectKind, tried};
use serde_json::{Value, json};

/// Colours, if there's somebody to see them.
pub struct Ink(pub bool);

impl Ink {
    fn with(&self, code: &str, s: &str) -> String {
        if self.0 { format!("\u{1b}[{code}m{s}\u{1b}[0m") } else { s.into() }
    }
    pub fn strong(&self, s: &str) -> String {
        self.with("1", s)
    }
    pub fn weak(&self, s: &str) -> String {
        self.with("2", s)
    }
    pub fn bad(&self, s: &str) -> String {
        self.with("31", s)
    }
    pub fn fair(&self, s: &str) -> String {
        self.with("33", s)
    }
    pub fn good(&self, s: &str) -> String {
        self.with("32", s)
    }
}

fn is_odd(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// On one line and not too long. What's in a model mustn't be taken for anything else by a terminal or by what reads a log.
pub fn line(s: &str) -> String {
    let s: String = s.chars().map(|c| if is_odd(c) { ' ' } else { c }).collect();
    let s = quiet(&s.split_whitespace().collect::<Vec<_>>().join(" "));
    if s.chars().count() > 300 { s.chars().take(300).collect::<String>() + "…" } else { s }
}

/// Builds do what some lines in their log say: `::…` at the beginning at GitHub, and `##[…` and `##vso[…` anywhere at others.
fn quiet(s: &str) -> String {
    let s = s.replace("##[", "# #[").replace("##vso[", "# #vso[");
    if s.trim_start().starts_with("::") { s.replacen("::", ": :", 1) } else { s }
}

/// The same for a text of several lines.
pub fn text(s: &str) -> String {
    let s: String = s.chars().filter(|c| *c == '\n' || !is_odd(*c)).collect();
    s.split('\n').map(quiet).collect::<Vec<_>>().join("\n")
}

/// The day of a time in milliseconds, as in 2026-12-31.
pub fn day(ms: i64) -> String {
    // civil from days, as it's done everywhere
    let z = ms.div_euclid(86_400_000) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{m:02}-{d:02}", yoe + era * 400 + i64::from(m <= 2))
}

/// What's wrong with files, as compilers write it, so that editors and code hosts can lead there.
pub fn issues(l: &[Issue], file: &str) -> String {
    l.iter().take(50).map(|i| {
        let at = i.line.map(|l| format!(":{l}")).unwrap_or_default();
        let path = if i.path.is_empty() { String::new() } else { format!("{}: ", line(&i.path)) };
        format!("  {}{at}: {path}{}\n", line(if i.file.is_empty() { file } else { &i.file }), line(&i.message))
    }).collect::<String>().trim_end().to_string() + &if l.len() > 50 { format!("\n  and {} more", l.len() - 50) } else { String::new() }
}

fn changed(m: &Model, commands: &[Command], set: &ChangeSet) -> Vec<FieldChange> {
    let Ok(after) = tried(m, commands, 0) else { return vec![] };
    let mut l = history::told(m, &after, set);
    // nobody sees the root of a domain, and it has the same name
    l.retain(|c| !after.objects.get(&c.subject.id).or_else(|| m.objects.get(&c.subject.id)).is_some_and(|o| o.kind == ObjectKind::Root));
    l.sort_by_cached_key(|c| (history::kind_from(&c.subject.kind), c.subject.name.to_lowercase(), c.subject.id.clone(), c.field.clone()));
    l
}

pub fn value(v: &Value) -> String {
    match v {
        Value::Null => "nothing".into(),
        Value::String(s) => format!("“{}”", line(s)),
        v => line(&v.to_string()),
    }
}

/// One thing in each line: `+` for what's new, `~` for what changes and `-` for what goes.
pub fn changes(m: &Model, commands: &[Command], set: &ChangeSet, i: &Import, ink: &Ink) -> String {
    let mut out = String::new();
    for c in changed(m, commands, set) {
        let what = format!("{} “{}”", c.subject.kind, line(&c.subject.name));
        let null = Value::Null;
        out += &if !c.field.is_empty() {
            format!("{} {what}, {}: {} -> {}\n", ink.fair("~"), line(&c.field), value(c.before.as_ref().unwrap_or(&null)), value(c.after.as_ref().unwrap_or(&null)))
        } else if c.after.is_none() {
            format!("{} {what}\n", ink.bad("-"))
        } else {
            format!("{} {what}\n", ink.good("+"))
        };
    }
    for n in &i.notes {
        out += &format!("? {}{}{}\n", line(&n.file), n.line.map(|l| format!(":{l}: ")).unwrap_or_default(), line(&n.message));
    }
    for (what, n) in &i.skipped {
        out += &format!("? {n} {} in the file, and not taken over\n", line(what));
    }
    let n = |a: Action| i.rows.iter().filter(|r| r.action == a).count();
    out + &if set.changes.is_empty() { "There's nothing to change.\n".into() } else { format!("{} new, {} changed, {} gone, {} as they were.\n", n(Action::New), n(Action::Update), n(Action::Gone), n(Action::Keep)) }
}

pub fn change_json(m: &Model, commands: &[Command], set: &ChangeSet, i: &Import) -> Value {
    let n = |a: Action| i.rows.iter().filter(|r| r.action == a).count();
    json!({
        "nothing": set.changes.is_empty(), "counts": { "new": n(Action::New), "changed": n(Action::Update), "gone": n(Action::Gone), "same": n(Action::Keep) },
        "changes": changed(m, commands, set), "notes": i.notes.iter().map(|n| json!({ "file": n.file, "line": n.line, "message": n.message })).collect::<Vec<_>>(),
        "records": i.rows.iter().filter(|r| r.action != Action::Keep).map(|r| json!({ "kind": kind_id(r.kind), "name": r.name, "at": r.path, "action": match r.action { Action::New => "new", Action::Update => "changed", Action::Gone => "gone", Action::Keep => "same" } })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_are_right() {
        for (ms, d) in [(0, "1970-01-01"), (951_782_400_000, "2000-02-29"), (1_798_675_200_000, "2026-12-31"), (-86_400_000, "1969-12-31")] {
            assert_eq!(day(ms), d);
        }
    }

    #[test]
    fn nothing_in_a_model_can_speak_to_the_terminal() {
        assert_eq!(line("a\u{1b}[31mb\nc\u{202e}d"), "a [31mb c d");
        assert_eq!(text("a\u{1b}b\nc"), "ab\nc");
        assert_eq!(text("a\n  ::error::b\n::c d::e"), "a\n  : :error::b\n: :c d::e");
        assert_eq!(line("##vso[task] a::b ##[group]"), "# #vso[task] a::b # #[group]");
    }
}
