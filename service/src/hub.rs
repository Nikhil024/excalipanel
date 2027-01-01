//! The landscapes that are open. Each is changed by one request at a time, and whoever listens is told of each change in order.

use crate::error::{Error, Result};
use crate::orgs::{Caller, caller};
use crate::policy::{self, Right, Role};
use crate::store::Store;
use crate::{Clock, new_id};
use excalidraw_rs::architecture::review;
use excalidraw_rs::architecture::shared::{self, Deed, Delta, Refusal, Request, joined, joined_whole};
use excalidraw_rs::architecture::{ChangeSet, Id, Kind, Model, Project, Session, Showing, files_of};
pub use excalidraw_rs::architecture::images_of;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::sync::broadcast;

/// How many states are kept to join late changes with. They share nearly all they have.
const PAST: usize = 400;
/// Whoever is further behind than this loads it again.
pub const MOST_MISSED: usize = 1000;

#[derive(Clone, Debug)]
pub enum Event {
    Change(Arc<Delta>),
    /// Something that's no change of the project, such as a comment. If it's for some only, it says for whom.
    Other { name: &'static str, data: Value, only: Option<Id> },
}

/// Somebody's rights changed, so whoever listens has to look at theirs again.
#[derive(Clone, Debug)]
pub struct Rights {
    pub organization: Id,
    /// Nobody in particular if it can concern all.
    pub user: Option<Id>,
}

/// What to do if others changed something since.
#[derive(Clone, Copy, PartialEq)]
enum How {
    Joined,
    /// Joined, but a list is one thing.
    Whole,
    /// Nothing.
    AsItIs,
}

#[derive(Clone)]
struct Past {
    seq: u64,
    model: Model,
    drafts: Vec<(Id, Model)>,
}

pub struct Live {
    session: Session,
    /// What everybody sees of it, if there are proposals that only their makers do.
    open: Option<Project>,
    pub seq: u64,
    past: VecDeque<Past>,
    tell: broadcast::Sender<Event>,
    used: i64,
}

impl Live {
    /// What everybody who may look at it sees. Whatever has to do with proposals that only somebody sees asks for `project_for`.
    pub fn project(&self) -> &Project {
        self.open.as_ref().unwrap_or(self.session.project())
    }

    /// The number of the last change that's in it.
    pub fn at(&self) -> u64 {
        self.seq
    }

    /// The same with what's only for one of them.
    pub fn project_for(&self, user: &str) -> Project {
        let p = self.session.project();
        review::seen_by(p, Some(user)).unwrap_or_else(|| p.clone())
    }

    /// The images that are only in proposals that somebody doesn't see.
    pub fn images_hidden_from(&self, user: &str) -> BTreeSet<Id> {
        let p = self.session.project();
        let (hidden, seen): (Vec<_>, Vec<_>) = p.drafts.iter().partition(|d| review::private_to(d).is_some_and(|u| u != user));
        let mut out: BTreeSet<Id> = hidden.iter().flat_map(|d| images_of(&d.model)).collect();
        if !out.is_empty() {
            let models = std::iter::once(&p.model).chain(p.versions.iter().map(|v| &*v.model)).chain(seen.iter().flat_map(|d| [&*d.base, &d.model]));
            for i in models.flat_map(images_of) {
                out.remove(&i);
            }
        }
        out
    }

    /// Whether something is a proposal that only one person sees.
    pub fn is_hidden(&self, draft: &str) -> bool {
        review::is_private(self.session.project(), draft)
    }

    fn remember(&mut self) {
        let p = self.session.project();
        self.open = review::seen_by(p, None);
        let drafts = p.drafts.iter().map(|d| (d.id.clone(), d.model.clone())).collect();
        self.past.push_back(Past { seq: self.seq, model: p.model.clone(), drafts });
        if self.past.len() > PAST {
            self.past.pop_front();
        }
    }
}

const NOT_THEN: &str = "The proposal wasn't there then.";

/// What it was like then, and what was found.
type Found = (u64, Value);

pub struct Hub {
    store: Arc<Store>,
    clock: Clock,
    open: Mutex<HashMap<Id, Arc<Mutex<Live>>>>,
    rights: broadcast::Sender<Rights>,
    /// What the server found when it last looked by itself, so that it needn't open each landscape every minute.
    found: Mutex<HashMap<(Id, &'static str), Found>>,
}

fn held<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // whoever had it before may have panicked, but nothing is changed before it's kept
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Hub {
    pub fn new(store: Arc<Store>, clock: Clock) -> Hub {
        Hub { store, clock, open: Mutex::default(), rights: broadcast::channel(256).0, found: Mutex::default() }
    }

    fn live(&self, landscape: &str) -> Result<Arc<Mutex<Live>>> {
        loop {
            {
                let mut open = held(&self.open);
                match open.get(landscape) {
                    // something went wrong in the middle of a change, so it's what was kept that counts
                    Some(l) if l.is_poisoned() => drop(open.remove(landscape)),
                    Some(l) => return Ok(l.clone()),
                    None => {}
                }
            }
            // a large one takes a moment, which nobody else should wait for
            let (p, seq) = self.store.landscape(landscape)?;
            let mut l = Live { session: Session::new(p), open: None, seq, past: VecDeque::new(), tell: broadcast::channel(512).0, used: (self.clock)() };
            l.remember();
            let mut open = held(&self.open);
            if let Some(l) = open.get(landscape) {
                return Ok(l.clone());
            }
            // somebody else may have opened, changed and closed it since
            if self.store.seq(landscape)? == seq {
                let l = Arc::new(Mutex::new(l));
                open.insert(landscape.into(), l.clone());
                return Ok(l);
            }
        }
    }

    /// Finds something out about a landscape for the server itself. It's looked at again only if it, or what `key` stands for, changed. A
    /// landscape that nobody has open is closed again.
    pub fn find(&self, landscape: &str, what: &'static str, key: u64, f: impl FnOnce(&Project) -> Value) -> Result<Value> {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        (self.store.seq(landscape)?, key).hash(&mut h);
        let (now, at) = (h.finish(), (Id::from(landscape), what));
        if let Some((_, v)) = held(&self.found).get(&at).filter(|x| x.0 == now) {
            return Ok(v.clone());
        }
        let open = held(&self.open).get(landscape).cloned();
        let v = match open {
            Some(l) => f(held(&l).project()),
            None => f(&self.store.landscape(landscape)?.0),
        };
        held(&self.found).insert(at, (now, v.clone()));
        Ok(v)
    }

    /// Lets something look at a landscape as it is now. It doesn't ask who for.
    pub fn look<T>(&self, landscape: &str, f: impl FnOnce(&Live) -> T) -> Result<T> {
        let l = self.live(landscape)?;
        let mut l = held(&l);
        l.used = (self.clock)();
        Ok(f(&l))
    }

    /// Lets something look at the model, or at a proposal, as it was after a change that somebody had seen. What they ask for is worked out
    /// from that. It doesn't ask who for.
    pub fn seen<T>(&self, landscape: &str, seq: u64, draft: Option<&str>, f: impl FnOnce(&Model) -> T) -> Result<T> {
        let l = self.live(landscape)?;
        let (past, now, there) = {
            let l = held(&l);
            (l.past.iter().find(|p| p.seq == seq).cloned(), l.seq, draft.is_none_or(|d| l.project().drafts.iter().any(|x| x.id == d)))
        };
        if !there {
            return Err(Error::NotFound);
        }
        let past = past.map_or_else(|| self.older(landscape, seq, now), Ok)?;
        let m = match draft {
            None => past.model,
            Some(d) => match past.drafts.into_iter().find(|x| x.0 == d) {
                Some(x) => x.1,
                None => return Err(Error::Conflict(NOT_THEN.into())),
            },
        };
        Ok(f(&m))
    }

    /// Does what somebody asks for, if they may, and tells everybody. Gives what came of it.
    pub fn ask(&self, landscape: &str, user: &str, r: &Request) -> Result<Arc<Delta>> {
        self.asked(landscape, user, r, How::Joined)
    }

    /// The same for a program, which means a list as it says it.
    pub fn ask_whole(&self, landscape: &str, user: &str, r: &Request) -> Result<Arc<Delta>> {
        self.asked(landscape, user, r, How::Whole)
    }

    /// How it was after an older change, from what's kept. It's not in memory after a restart, or if nobody had the landscape open.
    fn older(&self, landscape: &str, seq: u64, now: u64) -> Result<Past> {
        if seq > now || now - seq > MOST_MISSED as u64 {
            return Err(Error::Behind);
        }
        let (p, seq) = self.store.landscape_at(landscape, seq).map_err(|e| if e == Error::NotFound { Error::Behind } else { e })?;
        Ok(Past { seq, drafts: p.drafts.iter().map(|d| (d.id.clone(), d.model.clone())).collect(), model: p.model })
    }

    /// The same, but only if nothing at all was changed since. For what's worked out from all of a landscape, such as an import.
    pub fn ask_as_it_is(&self, landscape: &str, user: &str, r: &Request) -> Result<Arc<Delta>> {
        self.asked(landscape, user, r, How::AsItIs)
    }

    fn asked(&self, landscape: &str, user: &str, r: &Request, how: How) -> Result<Arc<Delta>> {
        crate::error::checked(&r.id).map_err(|_| Error::Bad("The request needs an id of its own.".into()))?;
        let l = self.live(landscape)?;
        let mut l = held(&l);
        let c = caller(&self.store.db(), landscape, user)?;
        if let Some(d) = self.store.done(landscape, &r.id)? {
            return Ok(match review::told_to(&d, Some(user)) {
                review::Told::Some(d) => Arc::from(d),
                _ => Arc::new(d),
            });
        }
        c.check(policy::needed(&r.deed))?;
        // what only its maker sees isn't there for anybody else
        let theirs = |d: &&excalidraw_rs::architecture::Draft| review::private_to(d).is_some_and(|u| u != user);
        if r.deed.draft().is_some_and(|d| l.session.project().drafts.iter().filter(theirs).any(|x| x.id == *d)) {
            // it's said in the same words as of one that nobody ever made
            if r.base != l.seq && matches!(r.deed, Deed::Change { .. }) {
                return Err(Error::Conflict(NOT_THEN.into()));
            }
            let done = shared::carry_out(&mut Session::new(l.project_for(user)), &r.deed, &c.name, (self.clock)());
            return Err(done.err().map_or(Error::NotFound, |e| Refusal::Wrong(e).into()));
        }
        if matches!(r.deed, Deed::NewPrivateDraft { .. }) {
            crate::keys::people_only(&self.store.db(), user, "Only people have proposals that nobody else sees.")?;
        }
        if how == How::AsItIs && r.base != l.seq {
            return Err(Error::Behind);
        }
        let older = match &r.deed {
            Deed::Change { .. } if r.base != l.seq && !l.past.iter().any(|p| p.seq == r.base) => Some(self.older(landscape, r.base, l.seq)?),
            _ => None,
        };
        self.change(&mut l, landscape, Some((&c, &r.deed)), &r.id, |l, time| {
            l.session.user = c.user.clone();
            match &r.deed {
                Deed::Change { draft, label, commands } if r.base != l.seq => {
                    let past = older.as_ref().or_else(|| l.past.iter().find(|p| p.seq == r.base)).ok_or(Error::Behind)?;
                    let of = |p: &Past| match draft {
                        None => Some(p.model.clone()),
                        Some(d) => p.drafts.iter().find(|x| x.0 == *d).map(|x| x.1.clone()),
                    };
                    let Some(base) = of(past) else { return Err(Error::Conflict(NOT_THEN.into())) };
                    let p = l.session.project();
                    let d = draft.as_ref().map(|d| p.drafts.iter().find(|x| x.id == *d).cloned().ok_or_else(|| Error::Conflict("The proposal isn't there any more.".into()))).transpose()?;
                    let now = d.as_ref().map_or(&p.model, |d| &d.model);
                    let new = if how == How::Whole { joined_whole } else { joined }(&base, d.as_ref(), now, commands, &c.name, time)?;
                    if let Some(d) = draft {
                        l.session.show(Showing::Draft(d.clone()))?;
                    }
                    let done = l.session.become_model(new, label, &c.name, time);
                    l.session.show(Showing::Current)?;
                    done?;
                    Ok(())
                }
                deed => shared::carry_out(&mut l.session, deed, &c.name, time).map_err(|e| Refusal::Wrong(e).into()),
            }
        })
    }

    /// Does something that the server has a reason for by itself, such as a weekly version.
    pub fn by_itself(&self, landscape: &str, f: impl FnOnce(&mut Session) -> Result<()>) -> Result<Arc<Delta>> {
        let l = self.live(landscape)?;
        let mut l = held(&l);
        self.change(&mut l, landscape, None, &new_id(), |l, _| f(&mut l.session))
    }

    /// Changes a landscape, keeps that, and tells it. If any of it goes wrong, nothing was changed.
    fn change(&self, l: &mut Live, landscape: &str, by: Option<(&Caller, &Deed)>, request: &str, f: impl FnOnce(&mut Live, i64) -> Result<()>) -> Result<Arc<Delta>> {
        let time = (self.clock)();
        l.used = time;
        let before = l.session.project().clone();
        let done = f(l, time).and_then(|()| {
            let (by, deed) = by.unzip();
            let after = l.session.project();
            let mut d = Delta::between(&before, after);
            if d.is_empty() {
                return Ok((d, false));
            }
            if let Some(c) = by.filter(|c| c.role != Role::Admin) {
                if d.changes.iter().any(|x| x.kind == Kind::Team) {
                    policy::teams(&d.changes, &crate::teams::records(&self.store.db(), &c.organization)?)?;
                }
                let set = ChangeSet { revision: d.revision, changes: d.changes.clone() };
                policy::locks(&before.model, &after.model, &set, &c.teams)?;
            }
            self.has_images(landscape, &before, after)?;
            if let Some((c, deed)) = by.zip(deed) {
                crate::reviews::fits(&self.store.db(), landscape, c, deed, (&before, after), &d)?;
            }
            (d.seq, d.request, d.time) = (l.seq + 1, request.into(), time);
            d.author = by.map(|c| c.name.clone()).unwrap_or_default();
            // rights can be taken away while this was worked out
            if let Some(c) = by {
                let now = caller(&self.store.db(), landscape, &c.user)?;
                if (now.role, now.access, &now.teams) != (c.role, c.access, &c.teams) {
                    now.check(Right::Change)?;
                    return Err(Error::Conflict("What you may do was changed just now. Try again.".into()));
                }
            }
            self.store.add_change(landscape, by.map(|c| c.user.as_str()), &d, after)?;
            Ok((d, true))
        });
        match done {
            Ok((d, true)) => {
                l.seq = d.seq;
                l.remember();
                let d = Arc::new(d);
                let _ = l.tell.send(Event::Change(d.clone()));
                Ok(d)
            }
            Ok((mut d, false)) => {
                // it's as it was already
                (d.seq, d.request) = (l.seq, request.into());
                Ok(Arc::new(d))
            }
            Err(e) => {
                l.session = Session::new(before);
                // with a database elsewhere it can have been kept although nobody heard of that. Then it's read again
                if matches!(e, Error::Away(_)) && !self.store.seq(landscape).is_ok_and(|n| n == l.seq) {
                    held(&self.open).remove(landscape);
                }
                Err(e)
            }
        }
    }

    /// Images are sent before what shows them, so that nobody ever sees a hole.
    fn has_images(&self, landscape: &str, before: &Project, after: &Project) -> Result<()> {
        let used = |p: &Project| -> BTreeSet<Id> {
            let models = [&p.model].into_iter().chain(p.drafts.iter().map(|d| &d.model));
            models.flat_map(images_of).collect()
        };
        let known = used(before);
        for id in used(after).difference(&known) {
            if !self.store.has_image(landscape, id)? {
                return Err(Error::Bad("An image has to be sent before what shows it.".into()));
            }
        }
        Ok(())
    }

    /// Tells whoever has a landscape open of something that isn't a change of it.
    pub fn tell(&self, landscape: &str, name: &'static str, data: Value, only: Option<Id>) {
        let l = held(&self.open).get(landscape).cloned();
        if let Some(l) = l {
            let _ = held(&l).tell.send(Event::Other { name, data, only });
        }
    }

    /// The number that a landscape has now, and all that comes after it.
    pub fn listen(&self, landscape: &str) -> Result<(u64, broadcast::Receiver<Event>)> {
        let l = self.live(landscape)?;
        let mut l = held(&l);
        l.used = (self.clock)();
        Ok((l.seq, l.tell.subscribe()))
    }

    pub fn rights(&self) -> broadcast::Receiver<Rights> {
        self.rights.subscribe()
    }

    pub fn rights_changed(&self, organization: &str, user: Option<&str>) {
        let _ = self.rights.send(Rights { organization: organization.into(), user: user.map(Into::into) });
    }

    pub fn close(&self, landscape: &str) {
        held(&self.open).remove(landscape);
        held(&self.found).retain(|k, _| k.0 != landscape);
    }

    /// Lets go of those that nobody has open.
    /// Forgets everything that's open, whoever listens. They find that out, and ask again.
    pub fn forget(&self) {
        held(&self.open).clear();
        let _ = self.rights.send(Rights { organization: Id::new(), user: None });
    }

    pub fn tidy(&self) {
        let now = (self.clock)();
        held(&self.open).retain(|_, l| {
            // somebody may be about to change it
            let Ok(x) = l.try_lock() else { return true };
            x.tell.receiver_count() > 0 || Arc::strong_count(l) > 1 || now - x.used < 10 * 60 * 1000
        });
    }

    pub fn count(&self) -> usize {
        held(&self.open).len()
    }
}

/// A project with all images that it shows, to be put into a file.
pub fn with_images(store: &Store, landscape: &str, mut p: Project) -> Result<Project> {
    let models: Vec<&Model> = [&p.model].into_iter().chain(p.versions.iter().map(|v| &*v.model)).chain(p.drafts.iter().flat_map(|d| [&*d.base, &d.model])).collect();
    let ids: BTreeSet<Id> = models.into_iter().flat_map(images_of).collect();
    for id in ids {
        if let Some(f) = store.image(landscape, &id)? {
            p.files.insert(id, Arc::new(f));
        }
    }
    debug_assert!(files_of(&p.model, &p.files).len() <= p.files.len());
    Ok(p)
}
