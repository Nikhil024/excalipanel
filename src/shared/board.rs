//! The connection to one board: one that listens to what happens there, and one that sends, each on its own. What's put together with what is in
//! `crate::board::mirror`.

use super::listening::{End, Listens, Signs, held, keep_listening};
use super::wire::{self, Queue, Sender, queue};
use super::{Account, Trouble};
use crate::board::mirror::{Change, Id, News, Whole};
use crate::board::reference::{Now, Reference};
use crate::model::FileData;
use egui::Context;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

/// What the server says about a board, for whoever asks.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BoardInfo {
    pub id: Id,
    pub organization: Id,
    pub landscape: Option<Id>,
    pub folder: String,
    pub name: String,
    pub closed: bool,
    pub manages: bool,
    pub access: String,
    pub revision: u64,
    pub made_by: String,
    pub changed: i64,
    pub changed_by: String,
    pub deleted: Option<i64>,
    pub may: Vec<String>,
    pub settings: Value,
}

impl BoardInfo {
    pub fn may(&self, what: &str) -> bool {
        self.may.iter().any(|m| m == what)
    }
}

#[derive(Debug)]
pub enum Said {
    /// What whoever is signed in may do now. It comes first, and again when it changes.
    Info(Box<BoardInfo>),
    Online,
    Offline(String),
    News(Box<News>),
    /// All of it, with which of what was sent was done.
    Whole(Box<Whole>, Vec<Id>),
    Done(Id, u64),
    /// Somebody else was faster.
    Late(Id, u64),
    Refused(Id, String),
    Unanswered,
    NoImage(Id),
    Image(Box<FileData>),
    /// Somebody's pointer.
    Presence(Value),
    /// What objects are called now.
    References(BTreeMap<Reference, Now>),
    NoAccess,
    SignedOut,
}

enum Out {
    Change(Box<Change>),
    PutImage(Arc<FileData>),
    GetImages(Vec<Id>),
    References(Vec<Reference>),
}

pub struct Line {
    out: Sender<Out>,
    places: Sender<Value>,
    said: Receiver<Said>,
    signs: Signs,
    asked: Arc<Mutex<Vec<Id>>>,
    /// Something to try at once, instead of after a while.
    pub hurry: Arc<AtomicBool>,
    /// What this window is called for others.
    pub at: Id,
}

struct Shared {
    account: Account,
    board: Id,
    organization: Mutex<Id>,
    tell: std::sync::mpsc::Sender<Said>,
    ctx: Context,
    signs: Signs,
    seq: AtomicU64,
    /// The database that the copy is of. One that was put back from a backup is another one.
    of: Mutex<String>,
    /// What was sent and may have been done without anybody hearing of it.
    asked: Arc<Mutex<Vec<Id>>>,
    at: Id,
}

impl Shared {
    fn say(&self, s: Said) {
        let _ = self.tell.send(s);
        self.ctx.request_repaint();
    }

    fn path(&self, rest: &str) -> String {
        format!("/boards/{}{rest}", self.board)
    }

    async fn info(&self) -> Result<(), Trouble> {
        let i = info(&self.account, &self.board).await?;
        *held(&self.organization) = i.organization.clone();
        self.say(Said::Info(Box::new(i)));
        Ok(())
    }

    async fn whole(&self) -> Result<(), Trouble> {
        let asked = held(&self.asked).join(",");
        let (w, done) = fetch(&self.account, &self.board, &asked).await?;
        self.seq.store(w.seq, Ordering::Relaxed);
        *held(&self.of) = w.of.clone();
        self.say(Said::Whole(Box::new(w), done));
        Ok(())
    }

    async fn send(&self, o: &Out) -> Result<(), Trouble> {
        match o {
            Out::Change(c) => match self.account.ask("POST", &self.path("/changes"), Some(&serde_json::to_value(c).unwrap_or_default())).await {
                Ok(v) => self.say(Said::Done(c.id.clone(), v["seq"].as_u64().unwrap_or_default())),
                Err(Trouble::No(409, _, v)) if v["error"] == "late" => self.say(Said::Late(c.id.clone(), v["seq"].as_u64().unwrap_or_default())),
                // it's of another database, which whoever listens finds out as well
                Err(Trouble::No(410, ..)) => self.say(Said::Unanswered),
                Err(Trouble::No(_, why, _)) => self.say(Said::Refused(c.id.clone(), why)),
                Err(e) => {
                    self.say(Said::Unanswered);
                    return Err(e);
                }
            },
            Out::PutImage(f) => {
                let Some(b) = f.bytes() else { return Ok(()) };
                match self.account.send("PUT", &self.path(&format!("/images/{}", f.id)), Some((&f.mime_type, &b)), 120).await {
                    // if it's needed, the change that shows it is refused, and that's told
                    Ok(_) | Err(Trouble::No(..)) => {}
                    Err(e) => {
                        self.say(Said::NoImage(f.id.clone()));
                        return Err(e);
                    }
                }
            }
            Out::GetImages(ids) => {
                for (i, id) in ids.iter().enumerate() {
                    match image(&self.account, &self.board, id).await {
                        Ok(Some(f)) => self.say(Said::Image(Box::new(f))),
                        Ok(None) => {}
                        Err(e) => {
                            ids[i..].iter().for_each(|i| self.say(Said::NoImage(i.clone())));
                            return Err(e);
                        }
                    }
                }
            }
            Out::References(all) => {
                let path = format!("/organizations/{}/references", *held(&self.organization));
                let v = self.account.ask("POST", &path, Some(&json!({ "objects": all }))).await?;
                let now: Vec<Now> = serde_json::from_value(v).unwrap_or_default();
                self.say(Said::References(all.iter().cloned().zip(now).collect()));
            }
        }
        Ok(())
    }

    async fn keep_sending(&self, todo: &Queue<Out>) {
        // what shows an image is only asked for once that's there
        let mut without = false;
        while let Some(o) = todo.next().await {
            if self.signs.is_over() {
                return;
            }
            if matches!(o, Out::Change(_)) && std::mem::take(&mut without) {
                self.say(Said::Unanswered);
                continue;
            }
            let Err(e) = self.send(&o).await else { continue };
            without |= matches!(o, Out::PutImage(_));
            match e {
                Trouble::SignedOut => self.say(Said::SignedOut),
                Trouble::NotThere => self.say(Said::NoAccess),
                // whoever listens finds out by themselves whether there's a connection
                _ => {}
            }
        }
    }

    async fn keep_telling(&self, places: &Queue<Value>) {
        while let Some(mut v) = places.next().await {
            v = places.last().unwrap_or(v);
            let _ = self.account.send("POST", &self.path("/presence"), Some(("application/json", v.to_string().as_bytes())), 5).await;
        }
    }
}

impl Listens for Shared {
    fn account(&self) -> &Account {
        &self.account
    }

    fn signs(&self) -> &Signs {
        &self.signs
    }

    async fn begin(&self) -> Result<String, Trouble> {
        self.info().await?;
        Ok(format!("{}?after={}&as={}&of={}&asked={}", self.path("/events"), self.seq.load(Ordering::Relaxed), self.at, held(&self.of), held(&self.asked).join(",")))
    }

    async fn event(&self, name: &str, data: &str) -> Result<(), Trouble> {
        match name {
            "news" => {
                let n: News = serde_json::from_str(data).map_err(|e| Trouble::Away(format!("The server tells of something that can't be read: {e}")))?;
                self.seq.store(n.seq, Ordering::Relaxed);
                self.say(Said::News(Box::new(n)));
            }
            "ready" => self.say(Said::Online),
            "access" | "info" => self.info().await?,
            "no-access" => return Err(self.info().await.err().unwrap_or(Trouble::Away("The connection was ended".into()))),
            "behind" => {
                self.whole().await?;
                return Err(Trouble::Away(String::new()));
            }
            "presence" => self.say(Said::Presence(serde_json::from_str(data).unwrap_or_default())),
            _ => {}
        }
        Ok(())
    }

    fn ends(&self, e: End) {
        self.say(match e {
            End::SignedOut => Said::SignedOut,
            End::NoAccess => Said::NoAccess,
            End::Offline(why) => Said::Offline(why),
        });
    }
}

fn odd() -> Trouble {
    Trouble::Away("The server gave an answer that makes no sense".into())
}

pub async fn info(a: &Account, board: &str) -> Result<BoardInfo, Trouble> {
    serde_json::from_value(a.ask("GET", &format!("/boards/{board}"), None).await?).map_err(|_| odd())
}

/// All of a board but for its images, and which of what was asked for before was done.
pub async fn fetch(a: &Account, board: &str, asked: &str) -> Result<(Whole, Vec<Id>), Trouble> {
    let mut v = a.ask("GET", &format!("/boards/{board}/drawing?asked={asked}"), None).await?;
    let done = serde_json::from_value(v["done"].take()).unwrap_or_default();
    Ok((serde_json::from_value(v).map_err(|_| odd())?, done))
}

/// Nothing if the server doesn't have it either.
pub async fn image(a: &Account, board: &str, id: &str) -> Result<Option<FileData>, Trouble> {
    super::line::image_at(a, &format!("/boards/{board}/images/{id}"), id).await
}

impl Line {
    /// `seq` is the last change that's known, and `of` the database it's from.
    pub fn open(ctx: &Context, account: Account, board: &str, seq: u64, of: &str) -> Line {
        let (tell, said) = channel();
        let (out, todo) = queue::<Out>();
        let (signs, at) = (Signs::default(), crate::model::new_id());
        let asked = Arc::<Mutex<Vec<Id>>>::default();
        let s = Arc::new(Shared { account, board: board.into(), organization: Mutex::default(), tell, ctx: ctx.clone(), signs: signs.clone(), seq: AtomicU64::new(seq), of: Mutex::new(of.into()), asked: asked.clone(), at: at.clone() });
        let (listening, telling) = (s.clone(), s.clone());
        let (places, moves) = queue();
        wire::begin(move || async move { keep_listening(&listening).await });
        wire::begin(move || async move { telling.keep_telling(&moves).await });
        wire::begin(move || async move { s.keep_sending(&todo).await });
        Line { out, places, said, hurry: signs.hurry.clone(), signs, asked, at }
    }

    pub fn next(&self) -> Option<Said> {
        self.said.try_recv().ok()
    }

    pub fn change(&self, c: Change) {
        let _ = self.out.send(Out::Change(Box::new(c)));
    }

    /// What has no answer yet, to be asked about when the connection is back.
    pub fn asked(&self, all: Vec<Id>) {
        *held(&self.asked) = all;
    }

    pub fn put_image(&self, f: Arc<FileData>) {
        let _ = self.out.send(Out::PutImage(f));
    }

    pub fn get_images(&self, ids: Vec<Id>) {
        let _ = self.out.send(Out::GetImages(ids));
    }

    pub fn references(&self, all: Vec<Reference>) {
        let _ = self.out.send(Out::References(all));
    }

    pub fn place(&self, mut v: Value) {
        v["at"] = json!(self.at);
        let _ = self.places.send(v);
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        self.place(json!({ "gone": true }));
        self.signs.ended.store(true, Ordering::Relaxed);
    }
}
