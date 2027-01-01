//! Landscapes on a server, from the app's side: who's signed in where, the connection to each landscape that's open, and what's kept
//! on this computer for when there's none. What's done with a landscape itself is in `architecture::mirror`.
//!
//! Nothing here is ever used for files of one's own.

pub mod ask;
pub mod board;
pub mod line;
pub mod link;
mod listening;
#[cfg_attr(target_arch = "wasm32", path = "../web/sign_in.rs")]
pub mod sign_in;
#[cfg_attr(target_arch = "wasm32", path = "../web/wire.rs")]
mod wire;

#[cfg(not(target_arch = "wasm32"))]
pub use wire::now;
pub use wire::asking;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use wire::agent_for_pages;

use crate::app::{private_dir, write_file};
use crate::architecture::Id;
use crate::architecture::mirror::Kept;
use crate::model::Files;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};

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

/// What a server is asked.
struct Asked<'a> {
    account: &'a Account,
    method: &'a str,
    url: String,
    body: Option<(&'a str, &'a [u8])>,
}

impl Account {
    fn url(&self, path: &str) -> String {
        format!("{}/api{path}", self.server)
    }

    /// Asks the server something. The token goes nowhere else, as nothing is followed.
    pub async fn ask(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Trouble> {
        let bytes = body.map(|b| b.to_string().into_bytes());
        let text = self.send(method, path, bytes.as_deref().map(|b| ("application/json", b)), 60).await?;
        Ok(serde_json::from_slice(&text).unwrap_or(Value::Null))
    }

    pub async fn send(&self, method: &str, path: &str, body: Option<(&str, &[u8])>, seconds: u64) -> Result<Vec<u8>, Trouble> {
        let (status, bytes) = wire::send(&Asked { account: self, method, url: self.url(path), body }, seconds).await.map_err(Trouble::Away)?;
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

/// A copy of a board, the same way.
#[derive(Serialize, Deserialize)]
pub struct StoredBoard {
    pub server: String,
    pub user: Id,
    pub board: Id,
    pub info: board::BoardInfo,
    pub kept: crate::board::mirror::Kept,
    pub files: Value,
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

    /// For a page, which keeps nothing: neither tokens nor copies of landscapes.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn of(a: Account) -> Shelf {
        Shelf { dir: None, accounts: vec![a], writer: Default::default() }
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

    fn board_file(&self, a: &Account, board: &str) -> Option<PathBuf> {
        let name = self.file(a, &format!("board/{board}"))?.file_name()?.to_string_lossy().into_owned();
        Some(self.dir.as_ref()?.join(format!("board-{name}")))
    }

    pub fn keep_board(&self, a: &Account, info: &board::BoardInfo, kept: crate::board::mirror::Kept, files: &Files, of: &str) {
        let Some(f) = self.board_file(a, &info.id) else { return };
        let (server, user, info, files, of) = (a.server.clone(), a.user.clone(), info.clone(), files.clone(), of.to_string());
        self.later(Box::new(move || {
            let s = StoredBoard { server, user, board: info.id.clone(), info, kept, files: crate::model::files_to_json(&files), of };
            let done = private_dir(f.parent().expect("it's in a folder")).and_then(|()| write_file(&f, &serde_json::to_vec(&s)?));
            if let Err(e) = done {
                eprintln!("the copy of a board couldn't be written: {e}");
            }
        }));
    }

    pub fn stored_board(&self, a: &Account, board: &str) -> Option<StoredBoard> {
        self.finish();
        let s: StoredBoard = serde_json::from_slice(&std::fs::read(self.board_file(a, board)?).ok()?).ok()?;
        (s.server == a.server && s.user == a.user && s.board == board).then_some(s)
    }

    pub fn forget_board(&self, a: &Account, board: &str) {
        self.finish();
        if let Some(f) = self.board_file(a, board) {
            let _ = std::fs::remove_file(f);
        }
    }

    fn all_boards(&self) -> Vec<(PathBuf, StoredBoard)> {
        self.finish();
        let Some(d) = self.dir.as_ref().and_then(|d| std::fs::read_dir(d).ok()) else { return vec![] };
        let files = d.flatten().map(|f| f.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("board-")));
        files.filter_map(|p| Some((p.clone(), serde_json::from_slice(&std::fs::read(&p).ok()?).ok()?))).collect()
    }

    /// Boards with something that the server doesn't have yet: on which server, and what they're called.
    pub fn unsent_boards(&self) -> Vec<(String, String)> {
        let waits = |k: &crate::board::mirror::Kept| {
            let of = |l: &[Value]| l.iter().filter_map(|v| v["id"].as_str().map(|i| (i.to_string(), v.clone()))).collect::<std::collections::BTreeMap<_, _>>();
            k.paper != k.now_paper || of(&k.known) != of(&k.now)
        };
        self.all_boards().into_iter().map(|s| s.1).filter(|s| waits(&s.kept)).map(|s| (s.server, s.info.name)).collect()
    }

    fn all(&self) -> Vec<(PathBuf, Stored)> {
        self.finish();
        let Some(d) = self.dir.as_ref().and_then(|d| std::fs::read_dir(d).ok()) else { return vec![] };
        let files = d.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "json") && !p.ends_with("accounts.json") && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("board-")));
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
        for (p, _) in self.all_boards().into_iter().filter(|s| s.1.server == server && Some(s.1.user.as_str()) != but) {
            let _ = std::fs::remove_file(p);
        }
    }
}
