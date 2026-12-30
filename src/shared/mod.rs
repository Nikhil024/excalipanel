//! Landscapes on a server, from the app's side: who's signed in where, the connection to each landscape that's open, and what's kept
//! on this computer for when there's none. What's done with a landscape itself is in `architecture::mirror`.
//!
//! Nothing here is ever used for files of one's own.

pub mod line;
pub mod link;
pub mod sign_in;

use crate::app::{private_dir, write_file};
use crate::architecture::Id;
use crate::architecture::mirror::Kept;
use crate::model::Files;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

/// Somebody on a server. The token is what the server knows them by.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Account {
    pub server: String,
    pub user: Id,
    pub name: String,
    pub email: String,
    pub token: String,
}

/// How an account is written down.
#[derive(Serialize, Deserialize)]
struct Written {
    server: String,
    user: Id,
    name: String,
    email: String,
    /// Locked with a key that only this user of the computer has.
    token: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Access {
    None,
    View,
    Edit,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Organization {
    pub id: Id,
    pub name: String,
    pub role: String,
    #[serde(default)]
    pub settings: Value,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Listed {
    pub id: Id,
    pub name: String,
    pub access: Access,
    pub changed: i64,
}

/// What the server says about a landscape, for whoever asks.
#[derive(Clone, Debug, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct Info {
    pub name: String,
    pub organization: Id,
    pub role: String,
    pub may: Vec<String>,
    pub teams: std::collections::BTreeSet<Id>,
    pub settings: Value,
}

impl Info {
    pub fn may(&self, what: &str) -> bool {
        self.may.iter().any(|m| m == what)
    }
}

/// Why there's no answer that's of use.
#[derive(Clone, Debug, PartialEq)]
pub enum Trouble {
    /// There was none. It may be another time.
    Away(String),
    /// Nobody is signed in any more.
    SignedOut,
    /// It's there no more, or not for them.
    NotThere,
    /// The server says no. Has its status, a word for it, and a sentence.
    No(u16, String, Value),
}

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Trouble::Away(e) => e,
            Trouble::SignedOut => "You have to sign in there again",
            Trouble::NotThere => "It isn't there any more, or it isn't for you any more",
            Trouble::No(_, m, _) => m,
        })
    }
}

/// An address as it's kept: only its beginning, and with https unless it's on this computer.
pub fn tidy_address(s: &str) -> Result<String, &'static str> {
    let s = s.trim().trim_end_matches('/');
    let s = if s.contains("://") { s.to_string() } else { format!("https://{s}") };
    let rest = s.split_once("://").map(|r| r.1).unwrap_or_default();
    if rest.is_empty() || rest.contains(['?', '#', '@', ' ', '\\']) || !(s.starts_with("https://") || s.starts_with("http://")) {
        return Err("This isn't the address of a server");
    }
    if s.starts_with("http://") && !crate::ai::is_here(&s) {
        return Err("Without https others could read along, so this can't be used");
    }
    Ok(s)
}

pub(crate) fn agent(timeout: Option<u64>, here: bool) -> ureq::Agent {
    let c = ureq::Agent::config_builder().tls_config(crate::ai::tls()).http_status_as_error(false).max_redirects(0).timeout_connect(Some(Duration::from_secs(10)));
    let c = if here { c.proxy(None) } else { c };
    let c = match timeout {
        Some(s) => c.timeout_global(Some(Duration::from_secs(s))),
        // it lasts as long as something is open, but not until there's a first answer
        None => c.timeout_recv_response(Some(Duration::from_secs(20))),
    };
    c.build().into()
}

impl Account {
    fn url(&self, path: &str) -> String {
        format!("{}/api{path}", self.server)
    }

    /// Asks the server something. The token goes nowhere else, as nothing is followed.
    pub fn ask(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Trouble> {
        let bytes = body.map(|b| b.to_string().into_bytes());
        let text = self.send(method, path, bytes.as_deref().map(|b| ("application/json", b)), 60)?;
        Ok(serde_json::from_slice(&text).unwrap_or(Value::Null))
    }

    pub fn send(&self, method: &str, path: &str, body: Option<(&str, &[u8])>, seconds: u64) -> Result<Vec<u8>, Trouble> {
        let r = ureq::http::Request::builder().method(method).uri(self.url(path)).header("authorization", format!("Bearer {}", self.token));
        let agent = agent(Some(seconds), crate::ai::is_here(&self.server));
        let away = |e: ureq::Error| Trouble::Away(match e {
            ureq::Error::Timeout(_) => "The server took too long to answer".into(),
            e => format!("The server can't be reached: {e}"),
        });
        let odd = |e: ureq::http::Error| Trouble::Away(e.to_string());
        let mut a = match body {
            Some((mime, b)) => agent.run(r.header("content-type", mime).body(b).map_err(odd)?),
            None => agent.run(r.body(()).map_err(odd)?),
        }.map_err(away)?;
        let status = a.status().as_u16();
        let bytes = a.body_mut().with_config().limit(256 << 20).read_to_vec().map_err(away)?;
        if (200..300).contains(&status) {
            return Ok(bytes);
        }
        Err(trouble(status, &bytes))
    }
}

pub(crate) fn trouble(status: u16, body: &[u8]) -> Trouble {
    let v: Value = serde_json::from_slice(body).unwrap_or_default();
    let said: String = v["message"].as_str().unwrap_or_default().chars().filter(|c| !c.is_control()).take(300).collect();
    // something else than the server may answer, such as a proxy
    match status {
        401 if v["error"] == "sign-in" => Trouble::SignedOut,
        // an organization needs its single sign-on, which hasn't been done yet or is too long ago
        403 if v["error"] == "sso" => Trouble::SignedOut,
        404 if v["error"] == "not-found" => Trouble::NotThere,
        500.. | 429 => Trouble::Away(if said.is_empty() { format!("The server answered with error {status}") } else { said }),
        _ => Trouble::No(status, if said.is_empty() { format!("The server answered with error {status}") } else { said }, v),
    }
}

// --------------------------------------------------------------- what's kept on this computer

/// The folder with the accounts, and the copies of landscapes that were open.
pub struct Shelf {
    dir: Option<PathBuf>,
    pub accounts: Vec<Account>,
    /// Writes copies on the side, one after the other.
    writer: std::sync::OnceLock<Sender<Job>>,
}

type Job = Box<dyn FnOnce() + Send>;

/// A copy of a landscape with all it needs to be opened without a connection.
#[derive(Serialize, Deserialize)]
pub struct Stored {
    pub server: String,
    pub user: Id,
    pub landscape: Id,
    pub info: Value,
    pub kept: Kept,
    pub files: Value,
    /// The database of the server that it's a copy of.
    #[serde(default)]
    pub of: String,
}

impl Shelf {
    pub fn open(data: Option<&Path>) -> Shelf {
        let dir = data.map(|d| d.join("shared"));
        let written: Vec<Written> = dir.as_ref().and_then(|d| std::fs::read(d.join("accounts.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let accounts = written.into_iter().filter_map(|w| {
            let token = crate::secret::unlock(&w.token)?;
            Some(Account { server: w.server, user: w.user, name: w.name, email: w.email, token })
        }).collect();
        Shelf { dir, accounts, writer: Default::default() }
    }

    fn later(&self, job: Job) {
        let w = self.writer.get_or_init(|| {
            let (tx, rx) = channel::<Job>();
            std::thread::spawn(move || rx.iter().for_each(|j| j()));
            tx
        });
        let _ = w.send(job);
    }

    /// Waits until all is written.
    pub fn finish(&self) {
        if self.writer.get().is_some() {
            let (tx, rx) = channel();
            self.later(Box::new(move || {
                let _ = tx.send(());
            }));
            let _ = rx.recv();
        }
    }

    /// Writes the accounts down. Says whether all of them can be, as without a keyring there's nowhere safe for the tokens.
    fn write(&self) -> bool {
        let Some(d) = &self.dir else { return false };
        let all: Vec<Written> = self.accounts.iter().filter_map(|a| {
            Some(Written { server: a.server.clone(), user: a.user.clone(), name: a.name.clone(), email: a.email.clone(), token: crate::secret::lock(&a.token)? })
        }).collect();
        let whole = all.len() == self.accounts.len();
        let _ = private_dir(d);
        let done = serde_json::to_vec(&all).is_ok_and(|b| write_file(&d.join("accounts.json"), &b).is_ok());
        done && whole
    }

    pub fn account(&self, server: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.server == server)
    }

    /// Somebody signed in. There's one account for each server: of whoever was signed in there before nothing is left here.
    pub fn add(&mut self, a: Account) -> bool {
        self.forget_copies(&a.server, Some(&a.user));
        self.accounts.retain(|b| b.server != a.server);
        self.accounts.push(a);
        self.write()
    }

    pub fn remove(&mut self, server: &str) {
        self.forget_copies(server, None);
        self.accounts.retain(|a| a.server != server);
        self.write();
    }

    fn file(&self, a: &Account, landscape: &str) -> Option<PathBuf> {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        (&a.server, &a.user, landscape).hash(&mut h);
        Some(self.dir.as_ref()?.join(format!("{:016x}.json", h.finish())))
    }

    /// Has a copy be written.
    pub fn keep(&self, a: &Account, landscape: &str, info: &Info, kept: Kept, files: &Files, of: &str) {
        let Some(f) = self.file(a, landscape) else { return };
        let info = serde_json::json!({ "name": info.name, "organization": info.organization, "role": info.role, "may": info.may, "teams": info.teams, "settings": info.settings });
        let (server, user, landscape, files, of) = (a.server.clone(), a.user.clone(), landscape.into(), files.clone(), of.to_string());
        self.later(Box::new(move || {
            let s = Stored { server, user, landscape, info, kept, files: crate::model::files_to_json(&files), of };
            let done = private_dir(f.parent().expect("it's in a folder")).and_then(|()| write_file(&f, &serde_json::to_vec(&s)?));
            if let Err(e) = done {
                eprintln!("the copy of a shared landscape couldn't be written: {e}");
            }
        }));
    }

    pub fn stored(&self, a: &Account, landscape: &str) -> Option<Stored> {
        self.finish();
        let s: Stored = serde_json::from_slice(&std::fs::read(self.file(a, landscape)?).ok()?).ok()?;
        // two could have the same name by chance
        (s.server == a.server && s.user == a.user && s.landscape == landscape).then_some(s)
    }

    pub fn forget(&self, a: &Account, landscape: &str) {
        self.finish();
        if let Some(f) = self.file(a, landscape) {
            let _ = std::fs::remove_file(f);
        }
    }

    fn all(&self) -> Vec<(PathBuf, Stored)> {
        self.finish();
        let Some(d) = self.dir.as_ref().and_then(|d| std::fs::read_dir(d).ok()) else { return vec![] };
        let files = d.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "json") && !p.ends_with("accounts.json"));
        files.filter_map(|p| Some((p.clone(), serde_json::from_slice(&std::fs::read(&p).ok()?).ok()?))).collect()
    }

    /// Those that have something the server doesn't have yet.
    pub fn unsent(&self) -> Vec<(String, Id, String, usize)> {
        self.all().into_iter().map(|s| s.1).filter(|s| !s.kept.queue.is_empty()).map(|s| (s.server, s.landscape, s.info["name"].as_str().unwrap_or_default().into(), s.kept.queue.len())).collect()
    }

    /// `but` is whose copies may stay.
    fn forget_copies(&self, server: &str, but: Option<&str>) {
        for (p, _) in self.all().into_iter().filter(|s| s.1.server == server && Some(s.1.user.as_str()) != but) {
            let _ = std::fs::remove_file(p);
        }
    }
}
