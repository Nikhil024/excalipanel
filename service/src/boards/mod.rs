//! Boards (D10): free drawings beside the landscapes of an organization, or in one of them, that several people draw on at once. What's on one is
//! kept element by element, each with the number of the change that it's from, so that whoever was away is told only what's new. How changes are
//! put together is in the app's `board`, as it's whoever draws who does that. `docs/architecture/boards.md` has what's promised.

mod access;
mod keeping;
pub mod links;
mod pictures;
mod rights;
mod web;

pub use keeping::{Hub, Told};
pub use pictures::Part;
pub use rights::{Board, Seen, seen};
pub use web::{for_guests, routes};

use crate::error::{Error, Result, checked};
use crate::orgs::{caller, named, role};
use crate::policy::{Access, Right, Role};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id, request};
use excalidraw_rs::architecture::Id;
use excalidraw_rs::board::mirror;
use excalidraw_rs::board::order;
use excalidraw_rs::model::{Element, FileData, Files, Scene};
use rights::{FIELDS, Rights, row};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

pub const TABLES: &str = "
CREATE TABLE boards (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, landscape TEXT REFERENCES landscapes ON DELETE CASCADE,
  folder TEXT NOT NULL, name TEXT NOT NULL, closed INTEGER NOT NULL DEFAULT 0, made_by TEXT NOT NULL, request TEXT, created INTEGER NOT NULL,
  changed INTEGER NOT NULL, changed_by TEXT, deleted INTEGER, seq INTEGER NOT NULL, paper TEXT NOT NULL, paper_seq INTEGER NOT NULL DEFAULT 0,
  UNIQUE (organization, request)
) STRICT;
CREATE INDEX boards_in ON boards (landscape);
CREATE TABLE board_elements (
  board TEXT NOT NULL REFERENCES boards ON DELETE CASCADE, id TEXT NOT NULL, seq INTEGER NOT NULL, size INTEGER NOT NULL, image TEXT, element TEXT,
  PRIMARY KEY (board, id)
) STRICT;
CREATE INDEX board_elements_since ON board_elements (board, seq);
CREATE INDEX board_elements_images ON board_elements (board, image);
CREATE TABLE board_requests (
  board TEXT NOT NULL REFERENCES boards ON DELETE CASCADE, request TEXT NOT NULL, user TEXT NOT NULL, seq INTEGER NOT NULL, time INTEGER NOT NULL,
  PRIMARY KEY (board, request)
) STRICT;
CREATE TABLE board_images (
  board TEXT NOT NULL REFERENCES boards ON DELETE CASCADE, id TEXT NOT NULL, mime TEXT NOT NULL, print TEXT NOT NULL, sent INTEGER NOT NULL, bytes BLOB NOT NULL,
  PRIMARY KEY (board, id)
) STRICT;
CREATE TABLE board_grants (
  board TEXT NOT NULL REFERENCES boards ON DELETE CASCADE, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE, access TEXT NOT NULL,
  PRIMARY KEY (board, user)
) STRICT;
CREATE TABLE board_team_grants (
  board TEXT NOT NULL REFERENCES boards ON DELETE CASCADE, team TEXT NOT NULL REFERENCES teams ON DELETE CASCADE, access TEXT NOT NULL,
  PRIMARY KEY (board, team)
) STRICT;
CREATE INDEX board_team_grants_of ON board_team_grants (team);
CREATE TABLE board_links (
  id TEXT PRIMARY KEY, board TEXT NOT NULL REFERENCES boards ON DELETE CASCADE, print TEXT NOT NULL UNIQUE, name TEXT NOT NULL, password TEXT,
  ends INTEGER, made_by TEXT REFERENCES users ON DELETE SET NULL, created INTEGER NOT NULL
) STRICT;
CREATE INDEX board_links_of ON board_links (board);
CREATE TABLE board_link_sessions (
  print TEXT PRIMARY KEY, link TEXT NOT NULL REFERENCES board_links ON DELETE CASCADE, ends INTEGER NOT NULL, who TEXT, password INTEGER NOT NULL DEFAULT 1
) STRICT;
CREATE INDEX board_link_sessions_of ON board_link_sessions (link);
";

/// How many elements can be on a board, how large each can be, and all of them together.
pub const MOST_ELEMENTS: usize = 10_000;
pub const MOST_ELEMENT: usize = 512 << 10;
pub const MOST_TEXT: usize = 32 << 20;
/// How many images, and how large they can be together.
pub const MOST_IMAGES: i64 = 300;
pub const MOST_PIXELS: i64 = 200 << 20;
/// How many boards an organization can have.
pub const MOST_BOARDS: i64 = 2000;
/// For how long a board that was deleted can be had back.
pub const KEPT: i64 = 30 * 24 * 60 * 60 * 1000;
/// How long it's known what was asked for, for whoever asks once more.
const KNOWN: i64 = 14 * 24 * 60 * 60 * 1000;
const PAPER: &str = "#ffffff";

/// A board as it's listed, for somebody.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BoardInfo {
    pub id: Id,
    pub organization: Id,
    /// The landscape that it's in, if it isn't beside them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landscape: Option<Id>,
    pub folder: String,
    pub name: String,
    /// Whether it's only for those who were named.
    pub closed: bool,
    /// What whoever asks may do with it.
    pub access: Access,
    /// Whether they decide whom it's for, and can delete it.
    pub manages: bool,
    /// That of its last change.
    pub revision: u64,
    pub made_by: String,
    pub created: i64,
    pub changed: i64,
    pub changed_by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted: Option<i64>,
}

/// What a new one is to be.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NewBoard {
    /// The same one again gives the board that's there already.
    pub request: Id,
    pub name: String,
    pub folder: String,
    pub landscape: Option<Id>,
    pub closed: bool,
    /// As in a file, with its images.
    pub drawing: Option<Value>,
    /// Another board, of which this is a copy.
    pub from: Option<Id>,
}

/// What to change of one. What's left out stays.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChangedBoard {
    pub name: Option<String>,
    pub folder: Option<String>,
    /// Another landscape, or an empty text for none.
    pub landscape: Option<String>,
}

fn folder(f: &str) -> Result<String> {
    let all: Vec<String> = f.split('/').map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|p| !p.is_empty()).collect();
    let f = all.join(" / ");
    if f.chars().count() > 200 { Err(Error::Bad("The name of the folder is too long.".into())) } else { Ok(f) }
}

/// What somebody is called, also if they aren't in the organization any more.
fn name_of(db: &Connection, user: Option<&str>) -> Result<String> {
    let Some(u) = user else { return Ok(String::new()) };
    Ok(db.prepare_cached("SELECT name FROM names WHERE id = ?")?.query_row([u], |r| r.get(0)).optional()?.unwrap_or_default())
}

fn info(db: &Connection, s: &Seen) -> Result<BoardInfo> {
    let b = &s.board;
    Ok(BoardInfo {
        id: b.id.clone(), organization: b.organization.clone(), landscape: b.landscape.clone(), folder: b.folder.clone(), name: b.name.clone(), closed: b.closed, access: s.who.access,
        manages: s.manages(), revision: b.seq, made_by: name_of(db, Some(&b.made_by))?, created: b.created, changed: b.changed, changed_by: name_of(db, b.changed_by.as_deref())?, deleted: b.deleted,
    })
}

/// An uploaded drawing, as a board takes it: only what's shown, each with an id of its own that nobody else can have chosen on purpose.
fn from_file(v: &Value) -> Result<Scene> {
    let text = v.as_str().map_or_else(|| v.to_string(), Into::into);
    let mut s = Scene::parse(&text).map_err(Error::Bad)?;
    let odd = |id: &str| checked(id).is_err();
    let mut seen = std::collections::HashSet::new();
    let fine = s.elements.iter().all(|e| !odd(&e.id) && seen.insert(e.id.clone())) && s.files.keys().all(|f| !odd(f));
    if !fine {
        // some have ids that are addresses, or the same one twice
        let mut ids: HashMap<String, String> = HashMap::new();
        for e in &mut s.elements {
            let old = e.id.clone();
            let new = if ids.contains_key(&old) { new_id() } else { ids.entry(old).or_insert_with(new_id).clone() };
            Arc::make_mut(e).id = new;
        }
        let of = |i: &mut String| match ids.get(i) {
            Some(n) => *i = n.clone(),
            None => i.clear(),
        };
        let files: HashMap<String, String> = s.files.keys().map(|f| (f.clone(), new_id())).collect();
        for e in &mut s.elements {
            let e = Arc::make_mut(e);
            e.container_id.iter_mut().chain(&mut e.frame_id).for_each(of);
            e.start_binding.iter_mut().chain(&mut e.end_binding).for_each(|b| of(&mut b.element_id));
            e.bound_elements.iter_mut().flatten().for_each(|b| of(&mut b.id));
            e.file_id = e.file_id.as_ref().and_then(|f| files.get(f).cloned());
        }
        s.files = std::mem::take(&mut s.files).into_iter().filter_map(|(i, f)| { let i = files.get(&i)?.clone(); Some((i.clone(), Arc::new(FileData { id: i, ..(*f).clone() }))) }).collect();
    }
    // a file says what's above what by the order that they're in
    for e in &mut s.elements {
        let e = Arc::make_mut(e);
        e.extra.remove("index");
        e.version = e.version.clamp(0, mirror::OFTEN);
    }
    // one that others can't read, or that leads nowhere, is mended the same way as when a file is opened
    let mut ed = excalidraw_rs::editor::Editor::new(s);
    excalidraw_rs::board::loosen(&mut ed.scene);
    order::mend(&mut ed.scene.elements);
    Ok(ed.scene)
}

impl Service {
    /// The boards that somebody may look at, or those that were deleted and that they could have back.
    pub fn boards(&self, organization: &str, user: &str, gone: bool) -> Result<Vec<BoardInfo>> {
        let db = self.store.db();
        role(&db, organization, user)?;
        let q = format!("SELECT {FIELDS} FROM boards b LEFT JOIN landscapes l ON l.id = b.landscape WHERE b.organization = ? AND (b.landscape IS NULL OR l.deleted IS NULL)
            AND (b.deleted IS NOT NULL) = (? <> 0) ORDER BY b.changed DESC, b.id");
        let all: Vec<Board> = db.prepare_cached(&q)?.query_map(params![organization, gone], row)?.collect::<rusqlite::Result<_>>()?;
        let rights = Rights::new(&db, organization, user, None)?;
        let mut out = vec![];
        for b in all {
            match rights.of(&b) {
                Ok(who) => {
                    let s = Seen { made: rights.made(&b), board: b, who };
                    if !gone || s.manages() {
                        out.push(info(&db, &s)?);
                    }
                }
                Err(Error::NotFound) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(out)
    }

    pub fn board_info(&self, board: &str, user: &str) -> Result<BoardInfo> {
        let db = self.store.db();
        info(&db, &seen(&db, board, user, Right::Browse)?)
    }

    /// Adds a board: an empty one, one with what's in a file, or a copy of another one.
    pub fn new_board(&self, organization: &str, user: &str, n: &NewBoard) -> Result<Id> {
        let wrong = |_| Error::Bad("The request needs an id of its own.".into());
        let (request, folder) = (checked(&n.request).map_err(wrong)?, folder(&n.folder)?);
        let landscape = n.landscape.as_deref().filter(|l| !l.is_empty());
        // before all of it is read, and again when it's kept
        makes(&self.store.db(), organization, landscape, user)?;
        let from = n.from.as_deref().map(|b| self.board_scene(b, user)).transpose()?;
        let name = match (&from, n.name.trim()) {
            (Some((b, _)), "") => format!("{} copy", b.name),
            (_, name) => name.to_string(),
        };
        let name = named(&name)?;
        let scene = match (&from, &n.drawing) {
            (Some((_, s)), _) => s.clone(),
            (None, Some(d)) => from_file(d)?,
            (None, None) => Scene::default(),
        };
        let parts: Vec<String> = scene.elements.iter().map(|e| written(e)).collect::<Result<_>>()?;
        fits(parts.len(), parts.iter().map(String::len).sum())?;
        let used: BTreeSet<&String> = scene.elements.iter().filter_map(|e| e.file_id.as_ref()).collect();
        let now = self.now();
        let paper = scene.app_state.get("viewBackgroundColor").and_then(Value::as_str).filter(|p| is_paper(p)).unwrap_or(PAPER).to_string();
        let id = self.store.all(|t| {
            let q = "SELECT id, made_by FROM boards WHERE organization = ? AND request = ?";
            if let Some((id, by)) = t.query_row(q, params![organization, request], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).optional()? {
                // it was asked for before, and only the answer got lost
                return if by == user { Ok(id) } else { Err(wrong(Error::NotFound)) };
            }
            makes(t, organization, landscape, user)?;
            // what an assistant makes is of whoever let it in
            let maker = crate::keys::hears(t, user)?;
            if n.closed && maker.is_none() && role(t, organization, user)? != Role::Admin {
                // no other key gets at it after that, not even this one
                return Err(Error::NotAllowed("Only a key for admins can make a board that's only for those who are named.".into()));
            }
            has_room(t, organization)?;
            let id = new_id();
            t.execute(
                "INSERT INTO boards (id, organization, landscape, folder, name, closed, made_by, request, created, changed, changed_by, seq, paper) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?)",
                params![id, organization, landscape, folder, name, n.closed, user, request, now, now, user, paper],
            )?;
            if let Some(p) = maker.filter(|_| landscape.is_none() || n.closed) {
                // else they may what they may in the landscape, for as long as they do
                t.execute("INSERT INTO board_grants (board, user, access) VALUES (?, ?, 'edit')", params![id, p])?;
            }
            for (e, text) in scene.elements.iter().zip(&parts) {
                t.execute("INSERT INTO board_elements (board, id, seq, size, image, element) VALUES (?, ?, 1, ?, ?, ?)", params![id, e.id, text.len() as i64, e.file_id, text])?;
            }
            for f in used.iter().filter_map(|i| scene.files.get(*i)) {
                keeping::put_image(t, &id, f, now)?;
            }
            Ok(id)
        })?;
        request::note(|n| n.target = Some(("board", id.clone(), name.clone())));
        Ok(id)
    }

    pub fn change_board(&self, board: &str, user: &str, n: &ChangedBoard) -> Result<BoardInfo> {
        let out = self.store.all(|t| {
            let s = seen(t, board, user, Right::Change)?;
            if let Some(name) = &n.name {
                t.execute("UPDATE boards SET name = ? WHERE id = ?", params![named(name)?, board])?;
            }
            if let Some(f) = &n.folder {
                t.execute("UPDATE boards SET folder = ? WHERE id = ?", params![folder(f)?, board])?;
            }
            if let Some(l) = n.landscape.as_deref().map(|l| Some(l).filter(|l| !l.is_empty())).filter(|l| *l != s.board.landscape.as_deref()) {
                // others may see it by that, or not any more
                s.check(Right::Manage)?;
                makes(t, &s.board.organization, l, user)?;
                t.execute("UPDATE boards SET landscape = ? WHERE id = ?", params![l, board])?;
                let Some(maker) = crate::keys::hears(t, &s.board.made_by)? else { return info(t, &seen(t, board, user, Right::Browse)?) };
                if l.is_some() && !s.board.closed {
                    // whoever made it has no more of it than others in there, as if it had been made there
                    t.execute("DELETE FROM board_grants WHERE board = ? AND user = ? AND access = 'edit'", params![board, maker])?;
                } else if l.is_none() && role(t, &s.board.organization, &maker).is_ok() {
                    t.execute("INSERT OR IGNORE INTO board_grants (board, user, access) VALUES (?, ?, 'edit')", params![board, maker])?;
                }
            }
            info(t, &seen(t, board, user, Right::Browse)?)
        })?;
        self.boards.tell(board, "info", serde_json::json!({}));
        if n.landscape.is_some() {
            self.hub.rights_changed(&out.organization, None);
        }
        Ok(out)
    }

    /// Takes a board away from everybody. Whoever could do that can also have it back, for 30 days.
    pub fn delete_board(&self, board: &str, user: &str) -> Result<()> {
        let organization = self.store.all(|t| {
            let s = seen(t, board, user, Right::Manage)?;
            t.execute("UPDATE boards SET deleted = COALESCE(deleted, ?) WHERE id = ?", params![self.now(), board])?;
            Ok(s.board.organization)
        })?;
        // in this order, as whoever listens looks at that first
        self.hub.rights_changed(&organization, None);
        self.boards.close(board);
        Ok(())
    }

    pub fn restore_board(&self, board: &str, user: &str) -> Result<BoardInfo> {
        self.store.all(|t| {
            let s = seen(t, board, user, Right::Manage)?;
            if s.board.deleted.is_some_and(|d| d <= self.now() - KEPT) {
                return Err(Error::NotFound);
            }
            if s.board.deleted.is_some() {
                has_room(t, &s.board.organization)?;
            }
            t.execute("UPDATE boards SET deleted = NULL WHERE id = ?", [board])?;
            info(t, &seen(t, board, user, Right::Browse)?)
        })
    }

    /// A board as a drawing, with its images.
    pub(crate) fn board_scene(&self, board: &str, user: &str) -> Result<(Board, Scene)> {
        let db = self.store.db();
        let s = seen(&db, board, user, Right::Export)?;
        Ok((s.board, scene_of(&db, board)?))
    }

    /// Forgets what nobody can have back any more.
    pub fn forget_boards(&self) -> Result<usize> {
        let now = self.now();
        self.store.all(|t| {
            let n = t.execute("DELETE FROM boards WHERE deleted < ?", [now - KEPT])?;
            t.execute("DELETE FROM board_requests WHERE time < ?", [now - KNOWN])?;
            keeping::forget_images(t, None, now)?;
            t.execute("DELETE FROM board_link_sessions WHERE ends <= ?", [now])?;
            Ok(n)
        })
    }
}

fn has_room(t: &Connection, organization: &str) -> Result<()> {
    if count(t, organization)? >= MOST_BOARDS {
        return Err(Error::Conflict(format!("There can be {MOST_BOARDS} boards at most. Delete some that nobody needs any more.")));
    }
    Ok(())
}

/// Whether somebody can make a board: whoever edits, and in a landscape whoever may change that.
fn makes(db: &Connection, organization: &str, landscape: Option<&str>, user: &str) -> Result<()> {
    let Some(l) = landscape else {
        let r = role(db, organization, user)?;
        if crate::keys::is_key(db, user)? {
            // a key for some landscapes has nothing to do with what's beside them
            keys_everywhere(db, user)?;
        }
        if crate::plans::is_over(db, organization, request::now().map_or(0, |r| r.time))? {
            return Err(Error::NotAllowed(crate::plans::OVER.into()));
        }
        return if r >= Role::Editor { Ok(()) } else { Err(Error::NotAllowed("Only editors and admins make boards.".into())) };
    };
    let c = caller(db, l, user)?;
    if c.organization != organization {
        return Err(Error::NotFound);
    }
    c.check(Right::Change)
}

fn keys_everywhere(db: &Connection, key: &str) -> Result<()> {
    let all: bool = db.query_row("SELECT everywhere FROM keys WHERE id = ?", [key], |r| r.get(0))?;
    if all { Ok(()) } else { Err(Error::NotAllowed("This key is only for some landscapes, so it can only make boards in these.".into())) }
}

fn is_paper(p: &str) -> bool {
    p.len() <= 40 && (p == "transparent" || excalidraw_rs::color::parse(p).is_some())
}

fn written(e: &Element) -> Result<String> {
    let v = Value::Object(excalidraw_rs::board::join::fields(e));
    mirror::checked(&v, MOST_ELEMENT).map_err(|e| Error::Bad(e.into()))?;
    Ok(v.to_string())
}

fn fits(many: usize, size: usize) -> Result<()> {
    if many > MOST_ELEMENTS {
        return Err(Error::Conflict(format!("A board has room for {MOST_ELEMENTS} elements. Take something away, or go on with another board.")));
    }
    if size > MOST_TEXT {
        return Err(Error::Conflict("This board is too large. Take something away, or go on with another board.".into()));
    }
    Ok(())
}

/// All that's on a board, without asking who wants to know.
fn scene_of(db: &Connection, board: &str) -> Result<Scene> {
    let w = keeping::whole(db, board, String::new())?;
    let elements = mirror::in_order(&w.elements);
    let used: BTreeSet<&String> = elements.iter().filter_map(|e| e.file_id.as_ref()).collect();
    let mut files = Files::new();
    for i in used {
        if let Some(f) = keeping::image(db, board, i)? {
            files.insert(i.clone(), Arc::new(f));
        }
    }
    let app_state = [("viewBackgroundColor".to_string(), Value::from(w.paper))].into_iter().collect();
    Ok(Scene { elements, files, app_state })
}

/// Somebody isn't in an organization any more, so they were given nothing there either.
pub(crate) fn left(t: &Connection, organization: &str, user: &str) -> Result<()> {
    t.execute("DELETE FROM board_grants WHERE user = ? AND board IN (SELECT id FROM boards WHERE organization = ?)", params![user, organization])?;
    Ok(())
}

/// How many boards there are, for whoever wants to delete what they're in.
pub(crate) fn count(db: &Connection, organization: &str) -> Result<i64> {
    // those in a landscape that was deleted are gone with it
    let q = "SELECT count(*) FROM boards b LEFT JOIN landscapes l ON l.id = b.landscape WHERE b.organization = ? AND b.deleted IS NULL AND (b.landscape IS NULL OR l.deleted IS NULL)";
    Ok(db.query_row(q, [organization], |r| r.get(0))?)
}

/// What somebody was given for boards goes over to who they are now.
pub(crate) fn became(t: &Connection, organization: &str, was: &str, is: &str) -> Result<()> {
    let q = "UPDATE board_grants SET user = ?1 WHERE user = ?2 AND board IN (SELECT id FROM boards WHERE organization = ?3) AND board NOT IN (SELECT x.board FROM board_grants x WHERE x.user = ?1)";
    t.execute(q, params![is, was, organization])?;
    t.execute("UPDATE boards SET made_by = ?1 WHERE made_by = ?2 AND organization = ?3", params![is, was, organization])?;
    Ok(())
}
