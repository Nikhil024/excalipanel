//! A landscape on a server, through its API. The whole of it is fetched once, and all else is done here.

use super::told::{self, Ink, line, value};
use super::{AWAY, Ask, FILE, FOUND, REFUSED, Result, Stop, json_text, wrongly};
use excalidraw_rs::architecture::hand::Gone;
use excalidraw_rs::architecture::{Project, Session};
use excalidraw_rs::shared::tidy_address;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// How the keys of a server begin.
pub const KEY_STARTS: &str = "exk_";
/// How large a landscape can be.
const MOST: u64 = 256 << 20;

pub struct Server {
    address: String,
    landscape: String,
    key: String,
    agent: ureq::Agent,
}

struct Answer {
    status: u16,
    revision: Option<u64>,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or_default()
    }
}

pub fn is_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn agent(address: &str, seconds: u64) -> ureq::Agent {
    // the key goes nowhere else, so nothing is followed
    #[cfg(windows)]
    let tls = ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    #[cfg(not(windows))]
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let c = ureq::Agent::config_builder().tls_config(tls).http_status_as_error(false).max_redirects(0).timeout_connect(Some(Duration::from_secs(10.min(seconds)))).timeout_global(Some(Duration::from_secs(seconds)));
    let c = if excalidraw_rs::ai::is_here(address) { c.proxy(None) } else { c };
    c.build().into()
}

impl Server {
    pub fn from_env(env: &dyn Fn(&str) -> Option<String>, key: &str) -> Result<Server> {
        let get = |n: &str| env(n).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let (address, landscape) = (get("EXCALIPANEL_ADDRESS"), get("EXCALIPANEL_LANDSCAPE"));
        let there = [("EXCALIPANEL_ADDRESS", address.is_some()), ("EXCALIPANEL_LANDSCAPE", landscape.is_some()), ("EXCALIPANEL_KEY", !key.is_empty())];
        let missing: Vec<&str> = there.into_iter().filter(|t| !t.1).map(|t| t.0).collect();
        let (Some(address), Some(landscape), []) = (address, landscape, &missing[..]) else {
            let secret = if key.is_empty() { " Builds for pull requests from forks don't get any secrets." } else { "" };
            return Err(wrongly(format!("{} {} set.{secret}", missing.join(" and "), if missing.len() == 1 { "isn't" } else { "aren't" })));
        };
        if !key.starts_with(KEY_STARTS) || key.contains(char::is_whitespace) {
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
        Ok(Server { agent: agent(&address, 120), address, landscape, key: key.into() })
    }

    /// Which landscape of which server it is.
    pub fn place(&self) -> String {
        format!("server:{}/{}", self.address, self.landscape)
    }

    fn told(a: &Answer) -> Result<Value> {
        let v = a.json();
        if v.is_object() { Ok(v) } else { Err(Stop(AWAY, "The server doesn't answer as one of Excalipanel does.".into())) }
    }

    pub fn get(&self, path: &str) -> Result<Value> {
        Self::told(&self.ask("GET", path, None, &[])?)
    }

    /// Has the server do something. If the answer gets lost, asking again does it once.
    pub fn post(&self, path: &str, body: &Value) -> Result<Value> {
        let headers = [("idempotency-key", format!("cli-{}", excalidraw_rs::model::new_id()))];
        Self::told(&self.ask("POST", path, Some(("application/json", body.to_string().as_bytes())), &headers)?)
    }

    /// Asks once, for somebody who can't wait.
    pub fn soon(&self, path: &str) -> Result<Value> {
        let s = Server { agent: agent(&self.address, 4), address: self.address.clone(), landscape: self.landscape.clone(), key: self.key.clone() };
        match s.once("GET", path, None, &[]) {
            Ok((a, _)) if a.status == 200 => Self::told(&a),
            Ok((a, _)) => Err(refused(&a)),
            Err(e) => Err(Stop(AWAY, format!("The server at {} can't be asked. {}.", self.address, line(&e)))),
        }
    }

    fn once(&self, method: &str, path: &str, body: Option<(&str, &[u8])>, headers: &[(&str, String)]) -> std::result::Result<(Answer, Option<u64>), String> {
        let mut r = ureq::http::Request::builder().method(method).uri(format!("{}/api/v1/landscapes/{}{path}", self.address, self.landscape)).header("authorization", format!("Bearer {}", self.key));
        for (k, v) in headers {
            r = r.header(*k, v);
        }
        let mut a = match body {
            Some((mime, b)) => self.agent.run(r.header("content-type", mime).body(b).map_err(|e| e.to_string())?),
            None => self.agent.run(r.body(()).map_err(|e| e.to_string())?),
        }.map_err(|e| e.to_string())?;
        let number = |a: &ureq::http::Response<ureq::Body>, k: &str| a.headers().get(k).and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
        let (status, revision, wait) = (a.status().as_u16(), number(&a, "revision"), number(&a, "retry-after"));
        let body = a.body_mut().with_config().limit(MOST).read_to_vec().map_err(|e| e.to_string())?;
        Ok((Answer { status, revision, body }, wait))
    }

    /// Asks for something that can be asked for again. If there's no answer, or it's too much at once, it's tried a few times.
    fn ask(&self, method: &str, path: &str, body: Option<(&str, &[u8])>, headers: &[(&str, String)]) -> Result<Answer> {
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
                return Err(Stop(AWAY, format!("The server at {} can't be asked. {why}.", self.address)));
            }
            std::thread::sleep(Duration::from_secs(wait));
        }
    }

    /// Waits for a job.
    fn ended(&self, mut j: Value) -> Result<Value> {
        let id = j["id"].as_str().filter(|i| is_id(i)).ok_or_else(|| Stop(AWAY, format!("What's at {} doesn't answer as a server of Excalipanel does.", self.address)))?.to_string();
        let (begun, mut wait) = (Instant::now(), 100);
        while j["state"] == "waiting" || j["state"] == "running" {
            if begun.elapsed() > Duration::from_secs(600) {
                return Err(Stop(AWAY, format!("The server hasn't done it after 10 minutes. It may still: the job is {id}.")));
            }
            std::thread::sleep(Duration::from_millis(wait));
            wait = (wait * 2).min(2000);
            j = self.ask("GET", &format!("/jobs/{id}"), None, &[])?.json();
        }
        Ok(j)
    }

    /// Tells what runs somewhere. The same again changes nothing, so it can be tried again.
    pub fn tell_runs(&self, v: &Value) -> Result<Value> {
        Ok(self.ask("PUT", "/runs", Some(("application/json", v.to_string().as_bytes())), &[])?.json())
    }

    /// All of the landscape, or a proposal in it as if it were how things are.
    pub fn project(&self, draft: Option<&str>) -> Result<Project> {
        let body = json!({ "format": "excalipanel" }).to_string();
        let j = self.ask("POST", "/exports", Some(("application/json", body.as_bytes())), &[])?.json();
        let j = self.ended(j)?;
        if j["state"] != "done" {
            return Err(Stop(REFUSED, line(j["problem"]["message"].as_str().unwrap_or("The landscape can't be fetched."))));
        }
        let id = j["id"].as_str().unwrap_or_default().to_string();
        let file = self.ask("GET", &format!("/jobs/{id}/result"), None, &[])?;
        // nobody else has to have it after that
        let _ = self.once("DELETE", &format!("/jobs/{id}"), None, &[]);
        let text = String::from_utf8(file.body).map_err(|_| Stop(AWAY, "What the server sent isn't text.".into()))?;
        let mut p = Session::read(&text).map_err(|e| Stop(AWAY, format!("What the server sent can't be read: {e}")))?.project().clone();
        if let Some(d) = draft {
            p.model = p.drafts.iter().find(|x| x.id == d).map(|d| d.model.clone()).ok_or_else(|| wrongly(format!("There's no proposal with the id {}.", line(d))))?;
        }
        Ok(p)
    }

    /// Says what files would change there, and does it if that's asked for.
    pub fn change(&self, a: &Ask, sent: &[u8], gone: Gone, ink: &Ink, out: &mut String) -> Result<u8> {
        let rest = match gone {
            Gone::Keep => "keep",
            Gone::TakeOut => "remove",
            Gone::Force => "force",
        };
        let draft = match a.draft.as_deref() {
            Some(d) if is_id(d) => format!("&draft={d}"),
            Some(_) => return Err(wrongly("--draft needs the id of a proposal.")),
            None => String::new(),
        };
        let query = format!("?known={}&rest={rest}{draft}", if a.keep { "keep" } else { "update" });
        let file = line(&a.of[0]);
        // somebody may change something between looking and importing. Then it's looked at again, so that what was said is what's done
        for n in 0.. {
            let r = self.ask("POST", &format!("/imports/check{query}"), Some(("text/plain", sent)), &[])?;
            let (found, revision) = (r.json(), r.revision.unwrap_or_default());
            if !found["fine"].is_boolean() {
                return Err(Stop(AWAY, format!("What's at {} doesn't answer as a server of Excalipanel does.", self.address)));
            }
            if found["fine"] != true {
                return Err(Stop(FILE, format!("{file} can't be imported:\n{}", issues(&found["issues"], &file))));
            }
            let nothing = found["nothing"] == true;
            let said = if a.json { json_text(&found) } else { told_as_text(&found, ink) };
            if a.what == "diff" || nothing {
                *out += &said;
                return Ok(if a.exit_code && !nothing { FOUND } else { 0 });
            }
            let headers = [("idempotency-key", format!("cli-{}-{n}", excalidraw_rs::model::new_id())), ("expected-revision", revision.to_string())];
            let begun = self.ask("POST", &format!("/imports{query}"), Some(("text/plain", sent)), &headers)?;
            let j = self.ended(begun.json())?;
            if j["state"] == "done" {
                *out += &said;
                *out += &if a.json { json_text(&j) } else { format!("Imported. The landscape is at revision {} now.\n", j["revision"]) };
                return Ok(0);
            }
            let p = &j["problem"];
            if p["error"] == "conflict" && n < 3 {
                continue;
            }
            let wrong = issues(&p["issues"], &file);
            return Err(Stop(if wrong.is_empty() { REFUSED } else { FILE }, format!("{}\n{wrong}", line(p["message"].as_str().unwrap_or("It failed."))).trim_end().into()));
        }
        unreachable!("it gives up before that")
    }
}

fn issues(l: &Value, file: &str) -> String {
    let all: Vec<excalidraw_rs::architecture::Issue> = l.as_array().into_iter().flatten().map(|i| excalidraw_rs::architecture::Issue {
        file: i["file"].as_str().unwrap_or_default().into(), path: i["path"].as_str().unwrap_or_default().into(), line: i["line"].as_u64().map(|l| l as usize), message: i["message"].as_str().unwrap_or_default().into(),
    }).collect();
    told::issues(&all, file)
}

fn told_as_text(found: &Value, ink: &Ink) -> String {
    let mut out = String::new();
    for c in found["changes"].as_array().into_iter().flatten() {
        let s = &c["subject"];
        let what = format!("{} “{}”", line(s["kind"].as_str().unwrap_or_default()), line(s["name"].as_str().unwrap_or_default()));
        out += &match c["field"].as_str() {
            Some(f) => format!("{} {what}, {}: {} -> {}\n", ink.fair("~"), line(f), value(&c["before"]), value(&c["after"])),
            None if c["after"].is_null() => format!("{} {what}\n", ink.bad("-")),
            None => format!("{} {what}\n", ink.good("+")),
        };
    }
    for e in found["effects"].as_array().into_iter().flatten() {
        out += &format!("! {}\n", line(e.as_str().unwrap_or_default()));
    }
    for n in found["notes"].as_array().into_iter().flatten() {
        out += &format!("? {}\n", line(n["message"].as_str().unwrap_or_default()));
    }
    let n = &found["counts"];
    let some = |k: &str| n[k].as_u64().unwrap_or(0);
    out + &if found["nothing"] == true { "There's nothing to change.\n".into() } else { format!("{} new, {} changed, {} gone, {} as they were.\n", some("new"), some("changed"), some("gone"), some("same")) }
}

/// Why the server doesn't do it, and what may help.
fn refused(a: &Answer) -> Stop {
    let said = line(a.json()["message"].as_str().unwrap_or_default());
    Stop(REFUSED, match a.status {
        300..=399 => "The server sends this elsewhere, and the key isn't sent along. Correct EXCALIPANEL_ADDRESS.".into(),
        401 => "The server doesn't know this key, or it was revoked or has ended.".into(),
        403 => format!("The key can't do this. {said}"),
        404 => "There's no such landscape or proposal, or the key isn't for it.".into(),
        _ if said.is_empty() => format!("The server answered with error {}.", a.status),
        _ => said,
    })
}
