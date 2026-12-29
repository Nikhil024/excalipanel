//! Brings a file with a model into a landscape on a server, from where there's nobody to look: a build, or a job at night. It says first
//! what would change, and does nothing if that's nothing.
//!
//! The key only comes from the environment, and is in nothing that this writes.

use excalidraw_rs::architecture::{MOST_BYTES, Project};
use excalidraw_rs::shared::tidy_address;
use excalipanel_service::v1::jobs;
use serde_json::Value;
use std::io::Read;
use std::process::ExitCode;
use std::time::{Duration, Instant};

const HELP: &str = "excalipanel-sync: a model from a file into a landscape on a server

  excalipanel-sync check <file>     says whether the file is right by itself. It needs no server and no key
  excalipanel-sync diff <file>      says what importing it would change. A key that only reads is enough
  excalipanel-sync import <file>    says it too, and imports it if there's something to change

The file is a model as YAML or JSON, or C4 diagrams of Mermaid. With - it's read from what comes in.

  --draft <id>    a proposal, rather than the landscape itself. For that a key that changes is enough
  --keep          leaves as it is what's in the landscape already, and only adds
  --json          writes what the server says as JSON

What it needs to know is in the environment:

  EXCALIPANEL_ADDRESS      the server, such as https://diagrams.example.com
  EXCALIPANEL_LANDSCAPE    the id of the landscape
  EXCALIPANEL_KEY          a key of the organization. It's never given in any other way

It ends with 0 if all is well, also if there was nothing to do. With 1 if it was called wrongly or something in the
environment is missing, with 2 if the file is wrong, with 3 if the server refuses, and with 4 if it can't be reached.";

/// Why it ends, with the number for whoever called it.
struct Stop(u8, String);

type Result<T> = std::result::Result<T, Stop>;

fn wrongly(s: impl Into<String>) -> Stop {
    Stop(1, s.into())
}

struct Ask {
    file: String,
    draft: Option<String>,
    keep: bool,
    json: bool,
}

struct Server {
    address: String,
    landscape: String,
    key: String,
    agent: ureq::Agent,
}

struct Answer {
    status: u16,
    revision: Option<u64>,
    json: Value,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let key = std::env::var("EXCALIPANEL_KEY").unwrap_or_default().trim().to_string();
    let _ = KEY.set(key.clone());
    let mut out = String::new();
    let done = run(&args, &key, &mut out);
    print!("{}", without(&out, &key));
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(Stop(n, e)) => {
            eprintln!("Error: {}", without(&e, &key));
            ExitCode::from(n)
        }
    }
}

static KEY: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Whatever is written goes through here, so that the key isn't in it, wherever it may have come back from.
fn without(s: &str, key: &str) -> String {
    if key.len() < 8 { s.into() } else { s.replace(key, "(the key)") }
}

/// On one line and not too long. What's in a model mustn't be taken for anything else by what reads the log.
fn line(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') { ' ' } else { c }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    // before it's cut, as half of it would be too much too
    let s = without(&s, KEY.get().map_or("", String::as_str));
    if s.chars().count() > 160 { s.chars().take(160).collect::<String>() + "…" } else { s }
}

fn run(args: &[String], key: &str, out: &mut String) -> Result<()> {
    // it would be in the list of running programs, and in the log of the build
    if args.iter().any(|a| a.contains(excalipanel_service::keys::START) && a.len() > 30) {
        return Err(wrongly("There's a key among the arguments, where others can see it. Put it into EXCALIPANEL_KEY, and give it another secret."));
    }
    let mut words = vec![];
    let mut ask = Ask { file: String::new(), draft: None, keep: false, json: false };
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--draft" => ask.draft = Some(rest.next().filter(|d| is_id(d)).ok_or_else(|| wrongly("--draft needs the id of a proposal."))?.clone()),
            "--keep" => ask.keep = true,
            "--json" => ask.json = true,
            "--help" | "-h" => words = vec!["help"],
            o if o.starts_with("--") => return Err(wrongly(format!("There's no {}. See excalipanel-sync --help.", line(o)))),
            w => words.push(w),
        }
    }
    match words[..] {
        [] | ["help"] => {
            *out += HELP;
            out.push('\n');
            if words.is_empty() { Err(wrongly("It has to say what to do.")) } else { Ok(()) }
        }
        ["check", f] => {
            if ask.draft.is_some() {
                return Err(wrongly("Only a server knows of proposals. Use diff for that."));
            }
            ask.file = f.into();
            check(&ask, &read(f)?, out)
        }
        [what @ ("diff" | "import"), f] => {
            ask.file = f.into();
            let s = Server::from_env(key)?;
            let text = read(f)?;
            if what == "diff" { s.diff(&ask, &text, out).map(drop) } else { s.import(&ask, &text, out) }
        }
        ["check" | "diff" | "import"] => Err(wrongly("It has to say which file.")),
        ["check" | "diff" | "import", ..] => Err(wrongly("One file at a time.")),
        [w, ..] => Err(wrongly(format!("There's no {}. See excalipanel-sync --help.", line(w)))),
    }
}

fn is_id(s: &str) -> bool {
    excalipanel_service::error::checked(s).is_ok()
}

fn read(file: &str) -> Result<String> {
    let mut b = vec![];
    let done = if file == "-" {
        std::io::stdin().take(MOST_BYTES as u64 + 1).read_to_end(&mut b)
    } else {
        std::fs::File::open(file).and_then(|f| f.take(MOST_BYTES as u64 + 1).read_to_end(&mut b))
    };
    done.map_err(|e| Stop(2, format!("{} can't be read: {e}.", line(file))))?;
    if b.len() > MOST_BYTES {
        return Err(Stop(2, format!("{} is larger than {} MB.", line(file), MOST_BYTES >> 20)));
    }
    let text = String::from_utf8(b).map_err(|_| Stop(2, format!("{} isn't text.", line(file))))?;
    if text.trim().is_empty() { Err(Stop(2, format!("There's nothing in {}.", line(file)))) } else { Ok(text) }
}

/// Looks at a file by the same rules as the app and the server, as if it came into a landscape with nothing in it.
fn check(a: &Ask, text: &str, out: &mut String) -> Result<()> {
    let (found, _) = jobs::look(&Project::empty("Empty", "Main").model, "", text, a.keep, 0);
    let v = serde_json::to_value(&found).map_err(|e| Stop(2, e.to_string()))?;
    if a.json {
        *out += &format!("{v:#}\n");
    }
    is_fine(a, &v)?;
    if !a.json {
        told_besides(&v, out);
        *out += &format!("{} is right by itself: {} records. What it refers to elsewhere only a server knows.\n", line(&a.file), found.counts.new + found.counts.same + found.counts.changed);
    }
    Ok(())
}

/// Stops with all that's wrong with the file, each with its line.
fn is_fine(a: &Ask, found: &Value) -> Result<()> {
    if found["fine"] == true {
        return Ok(());
    }
    let issues = found["issues"].as_array().cloned().unwrap_or_default();
    Err(Stop(2, format!("{} can't be imported:\n{}", line(&a.file), listed(&issues, &a.file).trim_end())))
}

/// As compilers write it, so that editors and code hosts can lead there.
fn listed(all: &[Value], file: &str) -> String {
    all.iter().map(|i| {
        let at = i["line"].as_u64().map(|l| format!(":{l}")).unwrap_or_default();
        let path = line(i["path"].as_str().unwrap_or_default());
        format!("  {}{at}: {}{}\n", line(file), if path.is_empty() { String::new() } else { format!("{path}: ") }, line(i["message"].as_str().unwrap_or_default()))
    }).collect()
}

/// What else there's to know: what comes along, what should be looked at, and what isn't read.
fn told_besides(found: &Value, out: &mut String) {
    let list = |k: &str| found[k].as_array().cloned().unwrap_or_default();
    for e in list("effects") {
        *out += &format!("! {}\n", line(e.as_str().unwrap_or_default()));
    }
    for n in list("notes") {
        *out += &format!("? {}\n", line(n["message"].as_str().unwrap_or_default()));
    }
    for s in list("skipped") {
        *out += &format!("? {} {} in the file, and not imported\n", s["count"], line(s["what"].as_str().unwrap_or_default()));
    }
    if found["fromIcepanel"] == true {
        *out += "? This was read as a file of IcePanel, which was only tried with files made for tests. Compare what comes of it\n";
    }
}

/// What changes, one thing on each line: + for what's new, ~ for what's changed and - for what goes.
fn told(found: &Value, out: &mut String) {
    let value = |v: &Value| match v {
        Value::Null => "nothing".into(),
        Value::String(s) => format!("“{}”", line(s)),
        v => line(&v.to_string()),
    };
    for c in found["changes"].as_array().into_iter().flatten() {
        let s = &c["subject"];
        let what = format!("{} “{}”", line(s["kind"].as_str().unwrap_or_default()), line(s["name"].as_str().unwrap_or_default()));
        *out += &match c["field"].as_str() {
            Some(f) => format!("~ {what}, {}: {} -> {}\n", line(f), value(&c["before"]), value(&c["after"])),
            None if c["after"].is_null() => format!("- {what}\n"),
            None => format!("+ {what}\n"),
        };
    }
    told_besides(found, out);
    let n = &found["counts"];
    *out += &if found["nothing"] == true { "There's nothing to change.\n".into() } else { format!("{} new, {} changed, {} as they were.\n", n["new"], n["changed"], n["same"]) };
}

impl Server {
    fn from_env(key: &str) -> Result<Server> {
        let get = |n: &str| std::env::var(n).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let (address, landscape) = (get("EXCALIPANEL_ADDRESS"), get("EXCALIPANEL_LANDSCAPE"));
        let there = [("EXCALIPANEL_ADDRESS", address.is_some()), ("EXCALIPANEL_LANDSCAPE", landscape.is_some()), ("EXCALIPANEL_KEY", !key.is_empty())];
        let missing: Vec<&str> = there.into_iter().filter(|t| !t.1).map(|t| t.0).collect();
        let (Some(address), Some(landscape), []) = (address, landscape, &missing[..]) else {
            let secret = if key.is_empty() { " Builds for pull requests from forks don't get any secrets." } else { "" };
            return Err(wrongly(format!("{} {} set.{secret}", missing.join(" and "), if missing.len() == 1 { "isn't" } else { "aren't" })));
        };
        if !key.starts_with(excalipanel_service::keys::START) || key.contains(char::is_whitespace) {
            return Err(wrongly("What's in EXCALIPANEL_KEY isn't a key of Excalipanel. It begins with exk_."));
        }
        if !is_id(&landscape) {
            return Err(wrongly("What's in EXCALIPANEL_LANDSCAPE isn't the id of a landscape."));
        }
        let address = match tidy_address(&address) {
            Ok(a) => a,
            // for a network of one's own, as the server itself has it
            Err(_) if address.starts_with("http://") && get("EXCALIPANEL_INSECURE").as_deref() == Some("yes") => address.trim_end_matches('/').into(),
            Err(e) => return Err(wrongly(format!("{e}: EXCALIPANEL_ADDRESS has to begin with https://."))),
        };
        // the key goes nowhere else, so nothing is followed
        let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
        let c = ureq::Agent::config_builder().tls_config(tls).http_status_as_error(false).max_redirects(0).timeout_connect(Some(Duration::from_secs(10))).timeout_global(Some(Duration::from_secs(120)));
        let c = if excalidraw_rs::ai::is_here(&address) { c.proxy(None) } else { c };
        Ok(Server { address, landscape, key: key.into(), agent: c.build().into() })
    }

    fn once(&self, method: &str, path: &str, body: Option<&str>, headers: &[(&str, String)]) -> std::result::Result<(Answer, Option<u64>), String> {
        let mut r = ureq::http::Request::builder().method(method).uri(format!("{}/api/v1/landscapes/{}{path}", self.address, self.landscape)).header("authorization", format!("Bearer {}", self.key));
        for (k, v) in headers {
            r = r.header(*k, v);
        }
        let mut a = match body {
            Some(b) => self.agent.run(r.header("content-type", "text/plain").body(b).map_err(|e| e.to_string())?),
            None => self.agent.run(r.body(()).map_err(|e| e.to_string())?),
        }.map_err(|e| e.to_string())?;
        let number = |a: &ureq::http::Response<ureq::Body>, k: &str| a.headers().get(k).and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
        let (status, revision, wait) = (a.status().as_u16(), number(&a, "revision"), number(&a, "retry-after"));
        let b = a.body_mut().with_config().limit(256 << 20).read_to_vec().map_err(|e| e.to_string())?;
        Ok((Answer { status, revision, json: serde_json::from_slice(&b).unwrap_or_default() }, wait))
    }

    /// Asks for something that can be asked for again. If there's no answer, or it's too much at once, it's tried a few times.
    fn ask(&self, method: &str, path: &str, body: Option<&str>, headers: &[(&str, String)]) -> Result<Answer> {
        let mut tries = 0;
        loop {
            tries += 1;
            let (why, wait) = match self.once(method, path, body, headers) {
                Ok((a, _)) if (200..300).contains(&a.status) => return Ok(a),
                Ok((a, wait)) if a.status == 429 => ("It has too much to do".to_string(), wait.unwrap_or(5).min(61)),
                Ok((a, _)) if a.status >= 500 => (format!("It answered with error {}", a.status), 1 << tries),
                Ok((a, _)) => return Err(refused(&a)),
                Err(e) => (line(&e), 1 << tries),
            };
            if tries == 4 {
                return Err(Stop(4, format!("The server at {} can't be asked. {why}.", self.address)));
            }
            std::thread::sleep(Duration::from_secs(wait));
        }
    }

    fn query(&self, a: &Ask) -> String {
        let draft = a.draft.as_ref().map(|d| format!("&draft={d}")).unwrap_or_default();
        format!("?known={}{draft}", if a.keep { "keep" } else { "update" })
    }

    /// Says what would change. Gives that, and the revision that it's for.
    fn diff(&self, a: &Ask, text: &str, out: &mut String) -> Result<(Value, u64)> {
        let r = self.ask("POST", &format!("/imports/check{}", self.query(a)), Some(text), &[])?;
        if !r.json["fine"].is_boolean() {
            return Err(Stop(4, format!("What's at {} doesn't answer as a server of Excalipanel does.", self.address)));
        }
        if a.json {
            *out += &format!("{:#}\n", r.json);
        }
        is_fine(a, &r.json)?;
        if !a.json {
            told(&r.json, out);
        }
        Ok((r.json, r.revision.unwrap_or_default()))
    }

    fn import(&self, a: &Ask, text: &str, out: &mut String) -> Result<()> {
        let run = excalipanel_service::new_id();
        // somebody may change something between looking and importing. Then it's looked at again, so that what was said is what's done
        for n in 0.. {
            let mut said = String::new();
            let (found, revision) = self.diff(a, text, &mut said)?;
            if found["nothing"] == true {
                *out += &said;
                return Ok(());
            }
            // the same if the answer gets lost, and another one for each run, as one that failed can be right the next time
            let headers = [("idempotency-key", format!("sync-{run}-{n}")), ("expected-revision", revision.to_string())];
            let begun = self.ask("POST", &format!("/imports{}", self.query(a)), Some(text), &headers)?;
            let j = self.ended(begun.json)?;
            if j["state"] == "done" {
                *out += &said;
                *out += &if a.json { format!("{j:#}\n") } else { format!("Imported. The landscape is at revision {} now.\n", j["revision"]) };
                return Ok(());
            }
            let p = &j["problem"];
            if p["error"] == "conflict" && n < 3 {
                continue;
            }
            let issues = p["issues"].as_array().cloned().unwrap_or_default();
            return Err(Stop(if issues.is_empty() { 3 } else { 2 }, format!("{}\n{}", line(p["message"].as_str().unwrap_or("It failed.")), listed(&issues, &a.file)).trim_end().into()));
        }
        unreachable!("it gives up before that")
    }

    /// Waits for a job.
    fn ended(&self, mut j: Value) -> Result<Value> {
        let id = j["id"].as_str().filter(|i| is_id(i)).ok_or_else(|| Stop(4, "The server didn't say what it began.".into()))?.to_string();
        let (begun, mut wait) = (Instant::now(), 100);
        while j["state"] == "waiting" || j["state"] == "running" {
            if begun.elapsed() > Duration::from_secs(600) {
                return Err(Stop(4, format!("The server hasn't done it after 10 minutes. It may still: the job is {id}.")));
            }
            std::thread::sleep(Duration::from_millis(wait));
            wait = (wait * 2).min(2000);
            j = self.ask("GET", &format!("/jobs/{id}"), None, &[])?.json;
        }
        Ok(j)
    }
}

/// Why the server doesn't do it, and what may help.
fn refused(a: &Answer) -> Stop {
    let said = line(a.json["message"].as_str().unwrap_or_default());
    Stop(3, match a.status {
        300..=399 => "The server sends this elsewhere, and the key isn't sent along. Correct EXCALIPANEL_ADDRESS.".into(),
        401 => "The server doesn't know this key, or it was revoked or has ended.".into(),
        403 => format!("The key can't do this. {said} An import needs a key for admins, or --draft and one that changes."),
        404 => "There's no such landscape or proposal, or the key isn't for it.".into(),
        _ if said.is_empty() => format!("The server answered with error {}.", a.status),
        _ => said,
    })
}
