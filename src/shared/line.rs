//! The connection to one landscape: a thread that listens to what happens there, and one that sends. The window never waits for
//! either. Both go on trying for as long as the landscape is open.

use super::{Account, Info, Trouble, agent, trouble};
use crate::architecture::shared::{Delta, Overlap, Request};
use crate::architecture::{Id, Project};
use crate::model::FileData;
use egui::Context;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The server says something each 20 seconds. If it doesn't for this long, the connection is only half there.
const SILENCE: Duration = Duration::from_secs(50);

#[derive(Debug)]
pub enum Said {
    /// What whoever is signed in may do now. It comes first, and again when it changes.
    Info(Box<Info>),
    /// From now on what others do comes at once.
    Online,
    Offline(String),
    Change(Box<Delta>),
    /// All of it, as too much was missed, with its number and what the server's database is called.
    Whole(Box<Project>, u64, String),
    /// Nothing had to be done for a request.
    Nothing(Id),
    Refused { request: Id, why: String, both: Vec<Overlap> },
    /// The server doesn't know any more what was there then.
    Behind(Id),
    /// A request got no answer, so it's to be asked again.
    Unanswered(Id),
    /// An image didn't get there, or didn't come.
    NoImage(Id),
    Image(Box<FileData>),
    /// Somebody's cursor, a comment, or something later.
    Other(String, Value),
    NoAccess,
    SignedOut,
}

enum Out {
    Request(Box<Request>),
    PutImage(Arc<FileData>),
    GetImages(Vec<Id>),
    /// A diagram or a flow was opened.
    View(Id),
}

pub struct Line {
    out: Sender<Out>,
    places: Sender<Value>,
    said: Receiver<Said>,
    ended: Arc<AtomicBool>,
    /// Something to try at once, instead of after a while.
    pub hurry: Arc<AtomicBool>,
    /// What this window is called for others.
    pub at: Id,
}

fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

struct Shared {
    account: Account,
    landscape: Id,
    tell: Sender<Said>,
    ctx: Context,
    ended: Arc<AtomicBool>,
    hurry: Arc<AtomicBool>,
    seq: AtomicU64,
    /// Whether all of it is needed, and not only what's new.
    anew: AtomicBool,
    /// The database that the copy is of. One that was put back from a backup is another one.
    of: Mutex<String>,
    organization: Mutex<Id>,
    at: Id,
}

impl Shared {
    fn say(&self, s: Said) {
        let _ = self.tell.send(s);
        self.ctx.request_repaint();
    }

    fn is_over(&self) -> bool {
        self.ended.load(Ordering::Relaxed)
    }

    /// Waits longer and longer, but not if somebody is in a hurry.
    fn wait(&self, times: u32) {
        let until = Instant::now() + Duration::from_millis(500 * 2u64.pow(times.min(6)));
        while Instant::now() < until && !self.is_over() && !self.hurry.swap(false, Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn path(&self, rest: &str) -> String {
        format!("/landscapes/{}{rest}", self.landscape)
    }

    fn info(&self) -> Result<(), Trouble> {
        let v = self.account.ask("GET", &self.path(""), None)?;
        let i: Info = serde_json::from_value(v).map_err(|_| Trouble::Away("The server gave an answer that makes no sense".into()))?;
        *self.organization.lock().unwrap_or_else(|e| e.into_inner()) = i.organization.clone();
        self.say(Said::Info(Box::new(i)));
        Ok(())
    }

    /// Listens until something goes wrong, and tells what.
    fn listen(&self, heard: &Arc<Mutex<Instant>>) -> Result<(), Trouble> {
        // first what's allowed now, as something may wait to be sent
        self.info()?;
        if self.anew.load(Ordering::Relaxed) {
            self.whole()?;
            self.anew.store(false, Ordering::Relaxed);
        }
        let url = format!("{}/api{}?after={}&as={}&of={}", self.account.server, self.path("/events"), self.seq.load(Ordering::Relaxed), self.at, held(&self.of));
        let agent = agent(None, crate::ai::is_here(&self.account.server));
        let away = |e: String| Trouble::Away(format!("The server can't be reached: {e}"));
        let mut a = agent.get(&url).header("authorization", format!("Bearer {}", self.account.token)).call().map_err(|e| away(e.to_string()))?;
        let status = a.status().as_u16();
        if status != 200 {
            return Err(trouble(status, &a.body_mut().read_to_vec().unwrap_or_default()));
        }
        let (mut name, mut data) = (String::new(), String::new());
        for line in BufReader::new(a.into_body().into_reader()).lines() {
            let line = line.map_err(|e| away(e.to_string()))?;
            *heard.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
            if self.is_over() {
                return Ok(());
            }
            if let Some(n) = line.strip_prefix("event:") {
                name = n.trim().into();
            } else if let Some(d) = line.strip_prefix("data:") {
                data.push_str(d.strip_prefix(' ').unwrap_or(d));
            } else if line.is_empty() && !name.is_empty() {
                self.event(&std::mem::take(&mut name), &std::mem::take(&mut data))?;
            }
        }
        Err(away("it ended".into()))
    }

    fn event(&self, name: &str, data: &str) -> Result<(), Trouble> {
        match name {
            "change" => {
                let d: Delta = serde_json::from_str(data).map_err(|e| Trouble::Away(format!("The server tells of something that can't be read: {e}")))?;
                let seq = d.seq;
                self.say(Said::Change(Box::new(d)));
                self.seq.store(seq, Ordering::Relaxed);
            }
            "ready" => {
                self.say(Said::Online);
                self.talk()?;
                self.inbox()?;
            }
            "access" => {
                self.info()?;
                self.talk()?;
            }
            "notice" => self.inbox()?,
            "no-access" => return Err(self.info().err().unwrap_or(Trouble::Away("The connection was ended".into()))),
            "behind" => {
                self.whole()?;
                return Err(Trouble::Away(String::new()));
            }
            n => self.say(Said::Other(n.into(), serde_json::from_str(data).unwrap_or_default())),
        }
        Ok(())
    }

    /// Asks for something that an older server may not have. Then there's none of it.
    fn if_there(&self, path: &str) -> Result<Value, Trouble> {
        match self.account.ask("GET", path, None) {
            Err(Trouble::NotThere | Trouble::No(..)) => Ok(json!([])),
            r => r,
        }
    }

    /// What people say, and who they are. What comes in the meantime is newer, and waits behind this.
    fn talk(&self) -> Result<(), Trouble> {
        let (threads, people) = (self.if_there(&self.path("/threads"))?, self.if_there(&self.path("/people"))?);
        let organization = self.organization.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let technologies = self.if_there(&format!("/organizations/{organization}/technologies"))?;
        let teams = self.if_there(&self.path("/teams"))?;
        self.say(Said::Other("talk".into(), json!({ "threads": threads, "people": people, "technologies": technologies, "teams": teams })));
        Ok(())
    }

    fn inbox(&self) -> Result<(), Trouble> {
        self.say(Said::Other("inbox".into(), self.if_there("/inbox")?));
        Ok(())
    }

    fn whole(&self) -> Result<(), Trouble> {
        let (p, seq, of) = fetch(&self.account, &self.landscape)?;
        self.say(Said::Whole(Box::new(p), seq, of.clone()));
        self.seq.store(seq, Ordering::Relaxed);
        *held(&self.of) = of;
        Ok(())
    }

    fn send(&self, o: &Out) -> Result<(), Trouble> {
        match o {
            Out::Request(r) => {
                let done = self.account.ask("POST", &self.path("/requests"), Some(&serde_json::to_value(r).unwrap_or_default()));
                match done {
                    // what came of it is told with all the others, in order
                    Ok(v) => {
                        // or it was told already, before all of it was loaded again
                        if serde_json::from_value::<Delta>(v).is_ok_and(|d| d.is_empty() || d.seq <= self.seq.load(Ordering::Relaxed)) {
                            self.say(Said::Nothing(r.id.clone()));
                        }
                        Ok(())
                    }
                    Err(Trouble::No(410, ..)) => {
                        self.say(Said::Behind(r.id.clone()));
                        Ok(())
                    }
                    Err(Trouble::No(_, why, v)) => {
                        let both = serde_json::from_value(v["both"].clone()).unwrap_or_default();
                        self.say(Said::Refused { request: r.id.clone(), why, both });
                        Ok(())
                    }
                    Err(e) => {
                        self.say(Said::Unanswered(r.id.clone()));
                        Err(e)
                    }
                }
            }
            Out::PutImage(f) => {
                let Some(b) = f.bytes() else { return Ok(()) };
                match self.account.send("PUT", &self.path(&format!("/images/{}", f.id)), Some((&f.mime_type, &b)), 120) {
                    // if it's needed, the request that shows it is refused, and that's told
                    Err(Trouble::No(..)) | Ok(_) => Ok(()),
                    Err(e) => {
                        self.say(Said::NoImage(f.id.clone()));
                        Err(e)
                    }
                }
            }
            Out::View(id) => {
                // it's only counted, so nobody has to know if it isn't
                let _ = self.account.ask("POST", &self.path("/views"), Some(&json!({ "item": id })));
                Ok(())
            }
            Out::GetImages(ids) => {
                for (i, id) in ids.iter().enumerate() {
                    match image(&self.account, &self.landscape, id) {
                        Ok(Some(f)) => self.say(Said::Image(Box::new(f))),
                        Ok(None) => {}
                        Err(e) => {
                            ids[i..].iter().for_each(|i| self.say(Said::NoImage(i.clone())));
                            return Err(e);
                        }
                    }
                }
                Ok(())
            }
        }
    }

    fn keep_sending(&self, todo: &Receiver<Out>) {
        // what shows an image is only asked for once that's there
        let mut without = false;
        while let Ok(o) = todo.recv() {
            if self.is_over() {
                return;
            }
            if let Out::Request(r) = &o
                && std::mem::take(&mut without)
            {
                self.say(Said::Unanswered(r.id.clone()));
                continue;
            }
            let Err(e) = self.send(&o) else { continue };
            without |= matches!(o, Out::PutImage(_));
            match e {
                Trouble::SignedOut => self.say(Said::SignedOut),
                Trouble::NotThere => self.say(Said::NoAccess),
                // whoever listens finds out by themselves whether there's a connection
                _ => {}
            }
        }
    }

    /// Tells where somebody is. Where they were a moment ago is of no use to anybody, so that's left out.
    fn keep_telling(&self, places: &Receiver<Value>) {
        while let Ok(mut v) = places.recv() {
            v = places.try_iter().last().unwrap_or(v);
            let _ = self.account.send("POST", &self.path("/presence"), Some(("application/json", v.to_string().as_bytes())), 5);
        }
    }
}

/// All of a landscape but for its images, the number of its last change, and what the server's database is called.
pub fn fetch(a: &Account, landscape: &str) -> Result<(Project, u64, String), Trouble> {
    let odd = || Trouble::Away("The server gave an answer that makes no sense".into());
    let mut v = a.ask("GET", &format!("/landscapes/{landscape}/project"), None)?;
    let p: Project = serde_json::from_value(v["project"].take()).map_err(|_| odd())?;
    Ok((p, v["seq"].as_u64().ok_or_else(odd)?, v["of"].as_str().unwrap_or_default().into()))
}

/// Nothing if the server doesn't have it either.
pub fn image(a: &Account, landscape: &str, id: &str) -> Result<Option<FileData>, Trouble> {
    match a.send("GET", &format!("/landscapes/{landscape}/images/{id}"), None, 120) {
        Ok(b) => {
            let mime = match image::guess_format(&b) {
                Ok(f) => f.to_mime_type(),
                Err(_) => "image/svg+xml",
            };
            let mut f = FileData::from_bytes(mime, &b);
            f.id = id.into();
            Ok(Some(f))
        }
        Err(Trouble::NotThere | Trouble::No(..)) => Ok(None),
        Err(e) => Err(e),
    }
}

impl Line {
    /// `seq` is the last change that's known, and `of` the database it's from. Without one all of it is sent first.
    pub fn open(ctx: &Context, account: Account, landscape: &str, seq: Option<u64>, of: &str) -> Line {
        let (tell, said) = channel();
        let (out, todo) = channel::<Out>();
        let (ended, hurry) = (Arc::<AtomicBool>::default(), Arc::<AtomicBool>::default());
        let at = crate::model::new_id();
        let s = Arc::new(Shared { account, landscape: landscape.into(), tell, ctx: ctx.clone(), ended: ended.clone(), hurry: hurry.clone(), seq: AtomicU64::new(seq.unwrap_or(0)), anew: AtomicBool::new(seq.is_none()), organization: Mutex::default(), of: Mutex::new(of.into()), at: at.clone() });
        let (listening, telling) = (s.clone(), s.clone());
        let (places, moves) = channel();
        std::thread::spawn(move || keep_listening(&listening));
        std::thread::spawn(move || telling.keep_telling(&moves));
        std::thread::spawn(move || s.keep_sending(&todo));
        Line { out, places, said, ended, hurry, at }
    }

    pub fn next(&self) -> Option<Said> {
        self.said.try_recv().ok()
    }

    pub fn request(&self, r: Request) {
        let _ = self.out.send(Out::Request(Box::new(r)));
    }

    pub fn put_image(&self, f: Arc<FileData>) {
        let _ = self.out.send(Out::PutImage(f));
    }

    pub fn get_images(&self, ids: Vec<Id>) {
        let _ = self.out.send(Out::GetImages(ids));
    }

    pub fn view(&self, id: &str) {
        let _ = self.out.send(Out::View(id.into()));
    }

    pub fn place(&self, mut v: Value) {
        v["at"] = json!(self.at);
        let _ = self.places.send(v);
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        self.place(json!({ "gone": true }));
        self.ended.store(true, Ordering::Relaxed);
    }
}

fn keep_listening(s: &Arc<Shared>) {
    let mut failed = 0;
    while !s.is_over() {
        let heard = Arc::new(Mutex::new(Instant::now()));
        let (send, get) = channel();
        // whoever reads from a connection that's only half there reads forever, so that's left to a thread that's let go of
        let (t, h) = (s.clone(), heard.clone());
        std::thread::spawn(move || drop(send.send(t.listen(&h))));
        let began = Instant::now();
        let end = loop {
            match get.recv_timeout(Duration::from_millis(500)) {
                Ok(r) => break r,
                Err(_) if s.is_over() => return,
                Err(_) if heard.lock().unwrap_or_else(|e| e.into_inner()).elapsed() > SILENCE => break Err(Trouble::Away("The server went silent".into())),
                Err(_) => {}
            }
        };
        if began.elapsed() > Duration::from_secs(30) {
            failed = 0;
        }
        match end {
            Ok(()) => return,
            Err(Trouble::SignedOut) => return s.say(Said::SignedOut),
            Err(Trouble::NotThere) => return s.say(Said::NoAccess),
            Err(Trouble::Away(e)) if e.is_empty() => {}
            Err(e) => {
                s.say(Said::Offline(e.to_string()));
                s.wait(failed);
                failed += 1;
            }
        }
    }
}
