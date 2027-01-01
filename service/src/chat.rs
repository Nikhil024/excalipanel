//! Messages for people in Slack, Teams and Discord, in the form that each of these takes: what happened, where, who did it, and a link. They're made of
//! the same events as those for programs. Nothing that somebody wrote can call everybody, hide a link or turn a text around in there.
//!
//! The forms are written from what these services describe: incoming webhooks of Slack with blocks, an Adaptive Card for a workflow of Teams, and an
//! embed of Discord. `docs/architecture/api-events.md` says what was compared. A message that's longer than one of them takes is refused as a whole, and
//! then those behind it wait, so each text is cut once it's written as it's sent.

use crate::error::{Error, Result};
use excalidraw_rs::architecture::webpage::is_odd;
use reqwest::Url;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// How many lines a message has, and how long each can be.
pub const LINES: usize = 10;
const LONG: usize = 300;
const TITLE: usize = 140;
/// The most letters that each takes: of a header and a section in Slack, and of a title and a description in Discord, where signs in front count as well.
const SLACK: (usize, usize) = (150, 3000);
const DISCORD: (usize, usize) = (256, 4096);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "WebhookForm")]
#[serde(rename_all = "kebab-case")]
pub enum Form {
    /// Signed JSON for programs, one for each event.
    #[default]
    Signed,
    Slack,
    Teams,
    Discord,
}

impl Form {
    pub fn is_chat(self) -> bool {
        self != Form::Signed
    }

    pub fn name(self) -> &'static str {
        match self {
            Form::Signed => "a program",
            Form::Slack => "Slack",
            Form::Teams => "Teams",
            Form::Discord => "Discord",
        }
    }

    /// Where a message is sent. Discord only says that something went wrong with one if it's asked to wait for that.
    pub fn asked_at(self, url: &str) -> String {
        match Url::parse(url) {
            Ok(mut u) if self == Form::Discord && !u.query_pairs().any(|(k, _)| k == "wait") => {
                u.query_pairs_mut().append_pair("wait", "true");
                u.into()
            }
            _ => url.into(),
        }
    }

    /// Whether an address is one that this service gives out. `elsewhere` are servers that whoever runs this one named for trying it out.
    pub fn takes(self, u: &Url, elsewhere: &[String]) -> Result<()> {
        if elsewhere.contains(&u.origin().ascii_serialization()) {
            return Ok(());
        }
        let host = u.host_str().unwrap_or_default().to_ascii_lowercase();
        let path = u.path();
        let under = |ends: &[&str]| ends.iter().any(|e| host.strip_suffix(e).is_some_and(|h| h.ends_with('.') && h.len() > 1));
        let (fits, like) = match self {
            Form::Signed => (true, ""),
            Form::Slack => (matches!(host.as_str(), "hooks.slack.com" | "hooks.slack-gov.com") && path.starts_with("/services/"), "https://hooks.slack.com/services/…"),
            Form::Discord => {
                let at = matches!(host.as_str(), "discord.com" | "discordapp.com" | "ptb.discord.com" | "canary.discord.com");
                (at && path.starts_with("/api/") && path.contains("/webhooks/"), "https://discord.com/api/webhooks/…")
            }
            Form::Teams => (under(&["logic.azure.com", "environment.api.powerplatform.com", "webhook.office.com"]), "https://….logic.azure.com/workflows/… or https://….environment.api.powerplatform.com/…"),
        };
        if fits { Ok(()) } else { Err(Error::Bad(format!("That isn't an address of {}. It's like {like}", self.name()))) }
    }
}

/// How much it matters, for the color at its side. Words say it too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Plain,
    Good,
    Bad,
}

/// What a message says, before it has a form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub title: String,
    pub lines: Vec<String>,
    /// How many more there were than lines.
    pub more: usize,
    pub by: Option<String>,
    /// What the landscape is called.
    pub within: String,
    pub link: String,
    pub tone: Tone,
}

/// A text as it can be shown anywhere: in one line, without signs that nobody sees, and without a word that calls everybody.
pub fn harmless(s: &str, most: usize) -> String {
    let s: String = s.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !is_odd(*c)).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut short: String = s.chars().take(most).collect();
    if short.len() < s.len() {
        short.push('…');
    }
    let mut out = String::with_capacity(short.len());
    let mut rest = short.as_str();
    while let Some(i) = rest.find(['@', '\u{ff20}', '\u{fe6b}']) {
        let at = rest[i..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&rest[..i + at]);
        rest = &rest[i + at..];
        // wherever one begins with a letter it could be a name there, and everybody, here and channel are names as well
        if rest.starts_with(|c: char| c.is_alphabetic() || matches!(c, '&' | '!')) {
            out.push('\u{200b}');
        }
    }
    out + rest
}

/// A text as `write` writes each of its letters, and no longer than it may be. It's counted as JavaScript does, which is never less than others count.
fn fitted(s: &str, most: usize, write: impl Fn(char, &mut String)) -> String {
    let long = |s: &str| s.chars().map(char::len_utf16).sum::<usize>();
    let (mut out, mut n, mut end) = (String::with_capacity(s.len()), 0, 0);
    for c in s.chars() {
        let from = out.len();
        write(c, &mut out);
        n += long(&out[from..]);
        if n > most {
            out.truncate(end);
            out.push('…');
            return out;
        }
        if n < most {
            end = out.len();
        }
    }
    out
}

fn as_it_is(c: char, out: &mut String) {
    out.push(c);
}

/// What Slack reads as its own signs in a text, so that none of them is one.
fn slack(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The same for Discord, whose texts are a kind of Markdown.
fn discord(c: char, out: &mut String) {
    if matches!(c, '\\' | '*' | '_' | '~' | '`' | '|' | '>' | '<' | '#' | '[' | ']' | '(' | ')' | '-' | ':') {
        out.push('\\');
    }
    out.push(c);
}

impl Said {
    fn tidy(&self) -> Said {
        Said {
            title: harmless(&self.title, TITLE),
            more: self.more + self.lines.len().saturating_sub(LINES),
            lines: self.lines.iter().take(LINES).map(|l| harmless(l, LONG)).filter(|l| !l.is_empty()).collect(),
            by: self.by.as_ref().map(|b| harmless(b, 100)).filter(|b| !b.is_empty()),
            within: harmless(&self.within, 100),
            link: self.link.clone(),
            tone: self.tone,
        }
    }

    fn below(&self) -> String {
        match &self.by {
            Some(b) => format!("{}, by {b}", self.within),
            None => self.within.clone(),
        }
    }

    /// How many more there are, if that's so.
    fn rest(&self) -> Option<String> {
        (self.more > 0).then(|| format!("and {} more", self.more))
    }

    /// All lines as one text. However long they are, it still says how many more there are.
    fn about(&self, most: usize, write: impl Fn(char, &mut String)) -> String {
        let rest = self.rest().map(|r| format!("\n{r}")).unwrap_or_default();
        (fitted(&self.lines.join("\n"), most - rest.len(), write) + &rest).trim_start().to_string()
    }

    /// The body that's sent.
    pub fn body(&self, form: Form) -> Value {
        let s = self.tidy();
        match form {
            Form::Signed => json!({}),
            Form::Slack => {
                let mut blocks = vec![json!({ "type": "header", "text": { "type": "plain_text", "text": fitted(&s.title, SLACK.0, as_it_is), "emoji": false } })];
                let about = s.about(SLACK.1, as_it_is);
                if !about.is_empty() {
                    // plain text isn't read for links, names or signs at all
                    blocks.push(json!({ "type": "section", "text": { "type": "plain_text", "text": about, "emoji": false } }));
                }
                blocks.push(json!({ "type": "context", "elements": [{ "type": "plain_text", "text": s.below(), "emoji": false }, { "type": "mrkdwn", "text": format!("<{}|Look at it>", slack(&s.link)) }] }));
                // what's read out and shown where there's no room for the blocks
                json!({ "text": slack(&format!("{} ({})", s.title, s.below())), "blocks": blocks, "unfurl_links": false, "unfurl_media": false })
            }
            Form::Discord => {
                let color = match s.tone {
                    Tone::Plain => 0x49_50_57,
                    Tone::Good => 0x2f_9e_44,
                    Tone::Bad => 0xe0_31_31,
                };
                json!({
                    "embeds": [{ "title": fitted(&s.title, DISCORD.0, discord), "url": s.link, "description": s.about(DISCORD.1, discord), "color": color, "footer": { "text": s.below() } }],
                    // even if one of them got through
                    "allowed_mentions": { "parse": [] },
                })
            }
            Form::Teams => {
                let run = |text: &str, more: Value| {
                    let mut v = json!({ "type": "TextRun", "text": text });
                    if let (Some(v), Value::Object(m)) = (v.as_object_mut(), more) {
                        v.extend(m);
                    }
                    // these aren't read as Markdown, which other texts of a card are. They came with 1.2, which is also as far as Teams on a phone reads
                    json!({ "type": "RichTextBlock", "inlines": [v] })
                };
                let color = match s.tone {
                    Tone::Plain => "Default",
                    Tone::Good => "Good",
                    Tone::Bad => "Attention",
                };
                let mut body = vec![run(&s.title, json!({ "weight": "Bolder", "size": "Medium", "color": color }))];
                body.extend(s.lines.iter().cloned().chain(s.rest()).map(|l| run(&l, json!({}))));
                body.push(run(&s.below(), json!({ "size": "Small", "isSubtle": true })));
                json!({
                    "type": "message",
                    "attachments": [{
                        "contentType": "application/vnd.microsoft.card.adaptive", "contentUrl": null,
                        "content": {
                            "$schema": "http://adaptivecards.io/schemas/adaptive-card.json", "type": "AdaptiveCard", "version": "1.2", "body": body,
                            "actions": [{ "type": "Action.OpenUrl", "title": "Look at it", "url": s.link }],
                        },
                    }],
                })
            }
        }
    }
}

// ------------------------------------------------------------------------ what's said of each

/// One thing that happened, as the events have it.
pub struct Piece<'a> {
    pub family: &'a str,
    pub how: &'a str,
    pub name: &'a str,
    pub record: Option<&'a Map<String, Value>>,
    pub before: Option<&'a Map<String, Value>>,
}

fn called(family: &str) -> &str {
    match family {
        "object" => "Object",
        "connection" => "Connection",
        "domain" => "Domain",
        "diagram" => "Diagram",
        "diagram-group" => "Group of diagrams",
        "flow" => "Flow",
        "tag" => "Tag",
        "tag-group" => "Group of tags",
        "technology" => "Technology",
        "version" => "Version",
        "decision" => "Decision",
        f => f,
    }
}

fn of<'a>(m: Option<&'a Map<String, Value>>, k: &str) -> &'a str {
    m.and_then(|m| m.get(k)).and_then(Value::as_str).unwrap_or_default()
}

fn named(v: Option<&Value>) -> String {
    let all: Vec<&str> = v.and_then(Value::as_array).into_iter().flatten().filter_map(|o| o["name"].as_str()).collect();
    match all.len() {
        0..=3 => all.join(", "),
        n => format!("{} and {} more", all[..2].join(", "), n - 2),
    }
}

/// What of something changed, without how it was: a name of a field says enough.
fn fields(before: &Map<String, Value>) -> String {
    let word = |k: &str| match k {
        "placements" | "edges" | "drawing" | "under" | "key" => "what's on it".to_string(),
        "steps" => "its steps".into(),
        "parent" | "domain" => "where it belongs".into(),
        k => k.chars().fold(String::new(), |mut s, c| { if c.is_uppercase() { s.push(' '); } s.extend(c.to_lowercase()); s }),
    };
    let mut all: Vec<String> = before.keys().filter(|k| !matches!(k.as_str(), "updated" | "created" | "camera" | "transitions")).map(|k| word(k)).collect();
    all.dedup();
    all.sort();
    all.dedup();
    all.truncate(8);
    all.join(", ")
}

impl Piece<'_> {
    /// The title for one alone, what else there's to say, and how much it matters.
    pub fn told(&self) -> (String, Vec<String>, Tone) {
        let r = self.record;
        let (name, how) = (self.name, self.how);
        let quoted = |s: &str| if s.is_empty() { String::new() } else { format!(" “{s}”") };
        match (self.family, how) {
            ("proposal", "created") => (format!("New proposal{}", quoted(name)), vec![of(r, "description").to_string()], Tone::Plain),
            ("proposal", "deleted") => ("A proposal was deleted".into(), vec![], Tone::Plain),
            ("proposal", _) => {
                let (word, tone) = match of(r, "state") {
                    "ready" => ("is ready for review", Tone::Plain),
                    "approved" => ("was approved", Tone::Good),
                    "changes-asked" => ("needs changes", Tone::Bad),
                    "merged" => ("was merged", Tone::Good),
                    "closed" => ("was closed", Tone::Plain),
                    _ => ("is being worked on", Tone::Plain),
                };
                (format!("Proposal{} {word}", quoted(name)), vec![], tone)
            }
            ("review", _) => {
                let (word, tone) = match of(r, "verdict") {
                    "approve" => ("was approved by", Tone::Good),
                    "ask-for-changes" => ("needs changes, says", Tone::Bad),
                    _ => ("was commented on by", Tone::Plain),
                };
                (format!("Proposal{} {word} {}", quoted(name), of(r, "by")), vec![of(r, "text").to_string()], tone)
            }
            ("release", "deleted") => (format!("Release {name} was deleted"), vec![], Tone::Plain),
            ("release", _) => {
                let place = r.and_then(|r| r["environment"]["name"].as_str()).unwrap_or_default();
                let (word, tone) = match of(r, "status") {
                    "live" => ("is live in", Tone::Good),
                    "failed" => ("failed in", Tone::Bad),
                    "taken-back" => ("was taken back in", Tone::Bad),
                    "under-way" => ("is on its way to", Tone::Plain),
                    _ => ("is planned for", Tone::Plain),
                };
                (format!("{} {name} {word} {place}", named(r.and_then(|r| r.get("objects")))), vec![], tone)
            }
            ("decision", _) => {
                let number = r.and_then(|r| r.get("number")).and_then(Value::as_u64).map(|n| format!(" {n}")).unwrap_or_default();
                let title = of(r, "title");
                let word = match (how, of(r, "status")) {
                    ("deleted", _) => "was deleted",
                    ("changed", _) if self.before.is_none_or(|b| !b.contains_key("status")) => "was changed",
                    (_, "accepted") => "was accepted",
                    (_, "rejected") => "was rejected",
                    (_, "superseded") => "was replaced by a later one",
                    (_, "deprecated") => "isn't followed any more",
                    _ => "was changed",
                };
                (format!("Decision{number}{} {word}", quoted(title)), vec![], Tone::Plain)
            }
            ("violation", "created") => (format!("A rule is broken: {name}"), vec![of(r, "text").to_string()], Tone::Bad),
            ("violation", _) => {
                let (word, tone) = match of(r, "what") {
                    "left" => ("Something was left as it is, in spite of a rule", Tone::Plain),
                    "unchecked" => ("A rule isn't looked at any more", Tone::Plain),
                    _ => ("A rule is kept again", Tone::Good),
                };
                (format!("{word}: {name}"), vec![of(r, "text").to_string()], tone)
            }
            ("comment", "created") => (format!("New comment on{}", quoted(name)), vec![of(r, "text").to_string()], Tone::Plain),
            ("comment", "deleted") => (format!("A comment on{} was deleted", quoted(name)), vec![], Tone::Plain),
            ("comment", _) => {
                let word = match of(r, "what") {
                    "answered" => "was answered",
                    "resolved" => "is resolved",
                    "reopened" => "is open again",
                    _ => "was changed",
                };
                (format!("A comment on{} {word}", quoted(name)), vec![of(r, "text").to_string()], Tone::Plain)
            }
            ("task", _) => {
                let word = match (how, of(r, "what")) {
                    ("created", _) => "New task about",
                    ("deleted", _) => "No task any more about",
                    (_, "done") => "Task done about",
                    (_, "reopened") => "Task open again about",
                    _ => "Task changed about",
                };
                let whose = [("for", of(r, "name")), ("until", of(r, "day"))].iter().filter(|x| !x.1.is_empty()).map(|x| format!("{} {}", x.0, x.1)).collect::<Vec<_>>().join(", ");
                (format!("{word}{}", quoted(name)), vec![if whose.is_empty() { String::new() } else { whose[..1].to_uppercase() + &whose[1..] }, of(r, "text").to_string()], Tone::Plain)
            }
            (f, h) => {
                let word = match h {
                    "created" => "was added",
                    "deleted" => "was deleted",
                    _ => "was changed",
                };
                let what = self.before.map(fields).filter(|w| !w.is_empty()).map(|w| format!("Changed: {w}"));
                (format!("{}{} {word}", called(f), quoted(name)), what.into_iter().collect(), Tone::Plain)
            }
        }
    }
}

/// One message for all that happened at once.
pub fn message(all: &[Piece], by: Option<String>, within: &str, link: String) -> Said {
    let base = Said { by, within: within.into(), link, ..Default::default() };
    if let [one] = all {
        let (title, lines, tone) = one.told();
        return Said { title, lines, tone, ..base };
    }
    let told: Vec<(String, Vec<String>, Tone)> = all.iter().take(LINES).map(Piece::told).collect();
    let bad = told.iter().any(|t| t.2 == Tone::Bad);
    Said { title: format!("{} changes in {within}", all.len()), more: all.len().saturating_sub(LINES), lines: told.into_iter().map(|t| t.0).collect(), tone: if bad { Tone::Bad } else { Tone::Plain }, ..base }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_is_called_by_a_name() {
        for s in ["@channel", "@here now", "x @everyone", "<!here>", "<@U123>", "<@&99>", "@\u{200b}channel", "@\u{202e}here", "＠everyone", "[x](https://evil.example)", "a\nb\u{7}"] {
            let said = Said { title: s.into(), lines: vec![s.into()], by: Some(s.into()), within: s.into(), link: "https://diagrams.example.com/landscapes/x".into(), ..Default::default() };
            for f in [Form::Slack, Form::Teams, Form::Discord] {
                let b = said.body(f).to_string();
                for no in ["@channel", "@here", "@everyone", "\u{202e}", "\\u0007"] {
                    assert!(!b.contains(no), "{s} in {}: {b}", f.name());
                }
            }
            // what Slack reads as signs only has its own link in it
            let v = said.body(Form::Slack);
            let marks: Vec<String> = std::iter::once(v["text"].as_str().unwrap().to_string()).chain(v["blocks"].as_array().unwrap().iter().flat_map(|b| b["elements"].as_array().cloned().unwrap_or_default()).filter(|e| e["type"] == "mrkdwn").map(|e| e["text"].as_str().unwrap().to_string())).collect();
            assert!(!marks[0].contains('<') && marks[1] == "<https://diagrams.example.com/landscapes/x|Look at it>");
            assert!(!said.body(Form::Discord)["embeds"][0]["description"].as_str().unwrap().contains("[x]("));
        }
    }

    #[test]
    fn none_is_longer_than_the_service_takes() {
        let long = |v: &Value| v.as_str().unwrap().encode_utf16().count();
        // each of these gets longer on the way: by a sign in front, by one behind, or as it's counted as two
        for c in ["*", "@a", "\u{1f600}", "x", "&"] {
            let s = c.repeat(700);
            for lines in [1, LINES, LINES + 5] {
                let said = Said { title: s.clone(), lines: vec![s.clone(); lines], by: Some(s.clone()), within: s.clone(), link: "https://diagrams.example.com/landscapes/x".into(), ..Default::default() };
                let b = said.body(Form::Slack);
                assert!(long(&b["text"]) <= 4000 && long(&b["blocks"][0]["text"]["text"]) <= 150 && long(&b["blocks"][1]["text"]["text"]) <= 3000, "{c}");
                let e = &said.body(Form::Discord)["embeds"][0];
                let n = [&e["title"], &e["description"], &e["footer"]["text"]].map(long);
                assert!(n[0] <= 256 && n[1] <= 4096 && n[2] <= 2048 && n.iter().sum::<usize>() <= 6000, "{c}: {n:?}");
                assert!(!e["title"].as_str().unwrap().contains("\\…"), "no sign is cut in two");
                assert!(said.body(Form::Teams).to_string().len() < 28 * 1024, "{c}");
                let more = lines > LINES;
                assert!(b["blocks"][1]["text"]["text"].as_str().unwrap().ends_with("and 5 more") == more && e["description"].as_str().unwrap().ends_with("and 5 more") == more);
            }
        }
        assert_eq!(fitted("abc", 3, as_it_is), "abc");
        assert_eq!(fitted("abcd", 3, as_it_is), "ab…");
    }

    #[test]
    fn only_their_own_addresses_are_taken() {
        let at = |f: Form, s: &str| f.takes(&Url::parse(s).unwrap(), &["http://127.0.0.1:9000".to_string()]).is_ok();
        for (f, s) in [
            (Form::Slack, "https://hooks.slack.com/services/T0/B0/x"), (Form::Discord, "https://discord.com/api/webhooks/1/x"), (Form::Discord, "https://discord.com/api/v10/webhooks/1/x"),
            (Form::Teams, "https://prod-12.westeurope.logic.azure.com:443/workflows/x/triggers/manual/paths/invoke?sig=y"), (Form::Teams, "https://default0.1a.environment.api.powerplatform.com/powerautomate/automations/direct/workflows/x?sig=y"),
            (Form::Slack, "http://127.0.0.1:9000/x"),
        ] {
            assert!(at(f, s), "{s}");
        }
        assert_eq!(Form::Discord.asked_at("https://discord.com/api/webhooks/1/x?thread_id=5"), "https://discord.com/api/webhooks/1/x?thread_id=5&wait=true");
        assert_eq!(Form::Discord.asked_at("https://discord.com/api/webhooks/1/x?wait=false"), "https://discord.com/api/webhooks/1/x?wait=false");
        assert_eq!(Form::Slack.asked_at("https://hooks.slack.com/services/x"), "https://hooks.slack.com/services/x");
        for (f, s) in [
            (Form::Slack, "https://hooks.slack.com.evil.example/services/x"), (Form::Slack, "https://slack.com/services/x"), (Form::Slack, "https://hooks.slack.com/other"), (Form::Teams, "https://logic.azure.com/x"),
            (Form::Teams, "https://evillogic.azure.com/x"), (Form::Discord, "https://discord.com/channels/1"), (Form::Discord, "https://127.0.0.1:9000/api/webhooks/1"), (Form::Slack, "https://discord.com/api/webhooks/1/x"),
        ] {
            assert!(!at(f, s), "{s}");
        }
    }
}
