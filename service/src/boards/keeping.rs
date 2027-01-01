//! What's kept of a board, and the boards that somebody has open. A change is taken if nobody changed the same elements since whoever asks looked.
//! Each is told to all who listen, in order.

use super::rights::seen;
use super::{MOST_ELEMENT, MOST_IMAGES, MOST_PIXELS, fits, is_paper};
use crate::error::{Error, Result, checked};
use crate::policy::Right;
use crate::sql::{Connection, OptionalExtension, params};
use crate::store::digest;
use crate::{Service, request};
use excalidraw_rs::architecture::Id;
use excalidraw_rs::board::mirror::{self, Change, News, Whole};
use excalidraw_rs::model::FileData;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::sync::broadcast;

/// Something that happens on a board.
#[derive(Clone, Debug)]
pub enum Told {
    News(Arc<News>),
    Other(&'static str, Arc<Value>),
}

struct Live {
    /// Whoever changes something has this, so that it's told in the order in which it was kept.
    turn: Arc<Mutex<()>>,
    tell: broadcast::Sender<Told>,
}

#[derive(Default)]
pub struct Hub(Mutex<HashMap<Id, Live>>);

fn held<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Hub {
    fn with<T>(&self, board: &str, f: impl FnOnce(&Live) -> T) -> T {
        f(held(&self.0).entry(board.into()).or_insert_with(|| Live { turn: Arc::default(), tell: broadcast::channel(256).0 }))
    }

    pub fn listen(&self, board: &str) -> broadcast::Receiver<Told> {
        self.with(board, |l| l.tell.subscribe())
    }

    pub fn tell(&self, board: &str, name: &'static str, data: Value) {
        if let Some(l) = held(&self.0).get(board) {
            let _ = l.tell.send(Told::Other(name, Arc::new(data)));
        }
    }

    pub fn close(&self, board: &str) {
        held(&self.0).remove(board);
    }

    pub fn forget(&self) {
        held(&self.0).clear();
    }

    /// Lets go of those that nobody has open.
    pub fn tidy(&self) {
        held(&self.0).retain(|_, l| l.tell.receiver_count() > 0 || Arc::strong_count(&l.turn) > 1);
    }
}

type Row = (Id, u64, Option<String>);

fn rows(db: &Connection, board: &str, after: u64) -> Result<Vec<Row>> {
    let mut q = db.prepare_cached("SELECT id, seq, element FROM board_elements WHERE board = ? AND seq > ? ORDER BY id")?;
    Ok(q.query_map(params![board, after as i64], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?)
}

fn now(db: &Connection, board: &str) -> Result<(u64, String, u64)> {
    let q = "SELECT seq, paper, paper_seq FROM boards WHERE id = ?";
    db.prepare_cached(q)?.query_row([board], |r| Ok((r.get::<_, i64>(0)? as u64, r.get(1)?, r.get::<_, i64>(2)? as u64))).optional()?.ok_or(Error::NotFound)
}

/// All that's on a board.
pub(super) fn whole(db: &Connection, board: &str, of: String) -> Result<Whole> {
    let (seq, paper, _) = now(db, board)?;
    let elements = rows(db, board, 0)?.into_iter().filter_map(|r| r.2).map(|e| serde_json::from_str(&e)).collect::<std::result::Result<_, _>>()?;
    Ok(Whole { seq, of, elements, paper })
}

/// Which of these requests were done.
pub(super) fn done(db: &Connection, board: &str, asked: &[Id]) -> Result<Vec<Id>> {
    let mut q = db.prepare_cached("SELECT 1 FROM board_requests WHERE board = ? AND request = ?")?;
    let mut out = vec![];
    for r in asked.iter().take(40) {
        if q.query_row([board, r.as_str()], |_| Ok(())).optional()?.is_some() {
            out.push(r.clone());
        }
    }
    Ok(out)
}

/// What's different since a change. Nothing if that's ahead of what there is.
pub(super) fn since(db: &Connection, board: &str, after: u64, asked: &[Id]) -> Result<Option<News>> {
    let (seq, paper, paper_seq) = now(db, board)?;
    if after > seq {
        return Ok(None);
    }
    let mut n = News { seq, done: done(db, board, asked)?, paper: (paper_seq > after).then_some(paper), ..Default::default() };
    for (id, _, e) in rows(db, board, after)? {
        match e {
            Some(e) => n.elements.push(serde_json::from_str(&e)?),
            None => n.gone.push(id),
        }
    }
    Ok(Some(n))
}

pub(super) fn image(db: &Connection, board: &str, id: &str) -> Result<Option<FileData>> {
    let found = db.query_row("SELECT mime, bytes FROM board_images WHERE board = ? AND id = ?", params![board, id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?)));
    Ok(found.optional()?.map(|(mime, bytes)| FileData { id: id.into(), ..FileData::from_bytes(&mime, &bytes) }))
}

/// An image that nothing shows any more is kept for this long after it was sent, as what shows it may still be on its way.
const ON_ITS_WAY: i64 = 60 * 60 * 1000;

/// Takes away images that nothing on a board shows any more, or on any board.
pub(super) fn forget_images(t: &Connection, board: Option<&str>, now: i64) -> Result<usize> {
    let q = "DELETE FROM board_images WHERE (?1 IS NULL OR board = ?1) AND sent < ?2 AND NOT EXISTS (SELECT 1 FROM board_elements e WHERE e.board = board_images.board AND e.image = board_images.id)";
    Ok(t.execute(q, params![board, now - ON_ITS_WAY])?)
}

pub(super) fn put_image(t: &Connection, board: &str, f: &FileData, now: i64) -> Result<()> {
    let bytes = f.bytes().ok_or_else(|| Error::Bad("An image can't be read.".into()))?;
    if !f.mime_type.starts_with("image/") || bytes.is_empty() || bytes.len() > 20 << 20 {
        return Err(Error::Bad("This isn't an image, or it's too large.".into()));
    }
    let print = digest(&bytes);
    let known: Option<String> = t.query_row("SELECT print FROM board_images WHERE board = ? AND id = ?", params![board, f.id], |r| r.get(0)).optional()?;
    match known {
        Some(k) if k != print => return Err(Error::Conflict("There's another image with the same id.".into())),
        Some(_) => {
            t.execute("UPDATE board_images SET sent = ? WHERE board = ? AND id = ?", params![now, board, f.id])?;
            return Ok(());
        }
        None => {}
    }
    let has_room = || -> Result<bool> {
        let (n, size): (i64, i64) = t.query_row("SELECT count(*), COALESCE(sum(length(bytes)), 0) FROM board_images WHERE board = ?", [board], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(n < MOST_IMAGES && size + bytes.len() as i64 <= MOST_PIXELS)
    };
    if !has_room()? && (forget_images(t, Some(board), now)? == 0 || !has_room()?) {
        return Err(Error::Conflict("There's no more room for images on this board.".into()));
    }
    t.execute("INSERT INTO board_images (board, id, mime, print, sent, bytes) VALUES (?, ?, ?, ?, ?, ?)", params![board, f.id, f.mime_type, print, now, bytes])?;
    Ok(())
}

/// What came of asking for a change.
#[derive(Clone, Debug, PartialEq)]
pub enum Came {
    /// It has this number.
    Done(u64),
    /// Somebody else changed one of these elements in the meantime. What they did is told with everything else, up to this number.
    Late(u64),
}

impl Service {
    /// Does what somebody asks for with a board, if they may, and tells everybody. All of it is done, or nothing.
    pub fn draw(&self, board: &str, user: &str, c: &Change) -> Result<Came> {
        let request = checked(&c.id).map_err(|_| Error::Bad("The request needs an id of its own.".into()))?;
        // who it is comes before looking at all of it
        seen(&self.store.db(), board, user, Right::Browse)?;
        if c.elements.len() + c.gone.len() > super::MOST_ELEMENTS {
            return Err(Error::Bad("This is too much at once.".into()));
        }
        let mut new: BTreeMap<Id, Option<(String, Option<Id>)>> = BTreeMap::new();
        for v in &c.elements {
            let e = mirror::checked(v, MOST_ELEMENT).map_err(|e| Error::Bad(e.into()))?;
            new.insert(e.id.clone(), Some((v.to_string(), e.file_id.clone())));
        }
        for i in &c.gone {
            new.insert(checked(i).map_err(|_| Error::Bad("An element has an id that can't be.".into()))?, None);
        }
        if c.paper.as_deref().is_some_and(|p| !is_paper(p)) {
            return Err(Error::Bad("The paper can't have that color.".into()));
        }
        let turn = self.boards.with(board, |l| l.turn.clone());
        let _turn = held(&turn);
        let (came, news) = self.store.all(|t| {
            // rights can have been taken away just now, and then nothing that was asked for before is told either
            let s = seen(t, board, user, Right::Browse)?;
            let known: Option<i64> = t.query_row("SELECT seq FROM board_requests WHERE board = ? AND request = ? AND user = ?", params![board, request, user], |r| r.get(0)).optional()?;
            if let Some(n) = known {
                return Ok((Came::Done(n as u64), None));
            }
            s.check(Right::Change)?;
            let (seq, _, _) = now(t, board)?;
            if c.base > seq {
                return Err(Error::Behind);
            }
            let mut q = t.prepare_cached("SELECT seq, size, element IS NOT NULL FROM board_elements WHERE board = ? AND id = ?")?;
            let mut added = (0i64, 0i64);
            let mut late = false;
            for (id, e) in &new {
                let was: Option<(i64, i64, bool)> = q.query_row([board, id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional()?;
                late |= was.is_some_and(|w| w.0 as u64 > c.base);
                added.0 += i64::from(e.is_some()) - i64::from(was.is_some_and(|w| w.2));
                added.1 += e.as_ref().map_or(0, |e| e.0.len() as i64) - was.map_or(0, |w| w.1);
            }
            if late {
                return Ok((Came::Late(seq), None));
            }
            if added.0 > 0 || added.1 > 0 {
                let (n, size): (i64, i64) = t.query_row("SELECT count(element), COALESCE(sum(size), 0) FROM board_elements WHERE board = ?", [board], |r| Ok((r.get(0)?, r.get(1)?)))?;
                fits((n + added.0).max(0) as usize, (size + added.1).max(0) as usize)?;
            }
            let shown: BTreeSet<&Id> = new.values().flatten().filter_map(|e| e.1.as_ref()).collect();
            for i in shown {
                // nobody is to see a hole
                let there = t.query_row("SELECT 1 FROM board_images WHERE board = ? AND id = ?", params![board, i], |_| Ok(())).optional()?;
                there.ok_or_else(|| Error::Bad("An image has to be sent before what shows it.".into()))?;
            }
            let (seq, time) = (seq + 1, self.now());
            for (id, e) in &new {
                let text = e.as_ref().map(|e| e.0.as_str());
                if text.is_none() && t.query_row("SELECT 1 FROM board_elements WHERE board = ? AND id = ?", [board, id], |_| Ok(())).optional()?.is_none() {
                    continue;
                }
                // of what's taken away only that is known, and not what it was
                t.execute(
                    "INSERT INTO board_elements (board, id, seq, size, image, element) VALUES (?, ?, ?, ?, ?, ?)
                        ON CONFLICT (board, id) DO UPDATE SET seq = excluded.seq, size = excluded.size, image = excluded.image, element = excluded.element",
                    params![board, id, seq as i64, text.map_or(0, |t| t.len() as i64), e.as_ref().and_then(|e| e.1.as_deref()), text],
                )?;
            }
            if let Some(p) = &c.paper {
                t.execute("UPDATE boards SET paper = ?, paper_seq = ? WHERE id = ?", params![p, seq as i64, board])?;
            }
            t.execute("INSERT INTO board_requests (board, request, user, seq, time) VALUES (?, ?, ?, ?, ?)", params![board, request, user, seq as i64, time])?;
            // somebody else would have the same number, if there were two servers
            let n = t.execute("UPDATE boards SET seq = ?1, changed = ?2, changed_by = ?3 WHERE id = ?4 AND seq = ?1 - 1 AND deleted IS NULL", params![seq as i64, time, user, board])?;
            if n != 1 {
                return Err(Error::Conflict("The board isn't there any more, or something else changed it.".into()));
            }
            let news = News { seq, elements: c.elements.clone(), gone: c.gone.clone(), paper: c.paper.clone(), done: vec![request.clone()] };
            Ok((Came::Done(seq), Some(news)))
        })?;
        if let Some(n) = news {
            self.boards.with(board, |l| drop(l.tell.send(Told::News(Arc::new(n)))));
        } else if matches!(came, Came::Late(_)) {
            request::note(|n| n.written = true);
        }
        Ok(came)
    }

    pub fn put_board_image(&self, board: &str, user: &str, f: &FileData) -> Result<()> {
        self.store.all(|t| {
            seen(t, board, user, Right::Change)?;
            put_image(t, board, f, self.now())
        })
    }
}
