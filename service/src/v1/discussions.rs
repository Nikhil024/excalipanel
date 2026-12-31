//! Comments with their answers, and links. Both are beside a landscape, so neither has anything to do with its revisions. Who may do what is
//! decided in `comments.rs` and `links.rs`, as for people. A key that only reads can do nothing of either but read comments.

use super::call::by_time;
use super::{Answer, Call, Operation, op};
use crate::comments::{Change, NewTask, NewThread, there};
use crate::error::{Error, Result, checked};
use crate::keys::Level;
use crate::links::{ChangedLink, LinkInfo, NewLink, body};
use crate::policy::Right;
use crate::sql::{Connection, OptionalExtension};
use axum::http::Method;
use excalidraw_rs::architecture::talk::{Anchor, Category, Message, Task, Thread};
use excalidraw_rs::architecture::{Id, plain_name};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Something that somebody said about a landscape. Its answers are a list of their own.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Comment {
    id: Id,
    /// Goes up with each change of it or its answers. It has nothing to do with that of the landscape.
    revision: u64,
    anchor: Anchor,
    /// What it's on is called this, or was when that was still there.
    about: String,
    category: Category,
    /// Whether it's kept at the top.
    pinned: bool,
    /// When it was resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    resolved: Option<i64>,
    /// The name of who did that.
    #[serde(skip_serializing_if = "Option::is_none")]
    resolved_by: Option<String>,
    #[serde(flatten)]
    said: Said,
    /// How many answers there are.
    replies: usize,
    /// When somebody said something here last.
    last: i64,
    /// Whose it is to do something about it, and until when. It's done once it's resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    task: Option<Task>,
}

/// What somebody said, and who.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct Said {
    user: Id,
    /// That of a key says that it's a program.
    name: String,
    /// Whether it's a key, or an assistant that somebody let in.
    program: bool,
    /// Whoever is mentioned stands in it as `<@id>`.
    text: String,
    /// The names of those who are mentioned, by their ids.
    people: BTreeMap<Id, String>,
    time: i64,
    /// When it was changed last.
    #[serde(skip_serializing_if = "Option::is_none")]
    edited: Option<i64>,
}

/// An answer to a comment.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct Reply {
    id: Id,
    /// The comment that it's an answer to.
    comment: Id,
    #[serde(flatten)]
    said: Said,
}

/// Somebody who can be mentioned.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct Reader {
    user: Id,
    name: String,
}

/// Which comments. Without any of these it's all of them.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichComments {
    resolved: Option<bool>,
    pinned: Option<bool>,
    category: Option<Category>,
    diagram: Option<Id>,
    object: Option<Id>,
    /// Those about a proposal. Without it both these and those about how things are now.
    draft: Option<Id>,
    /// Those that this person or key began.
    by: Option<Id>,
    /// Those where this person is mentioned.
    mentions: Option<Id>,
    /// Letters in what was said, also in the answers.
    text: Option<String>,
}

/// Where on a diagram.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Place {
    diagram: Id,
    /// The proposal that it's about. Without it it's about how things are now.
    draft: Option<Id>,
    /// The object on the diagram that it goes along with. Without it it's in an empty place.
    object: Option<Id>,
    /// From 0 to 1 over the object's box, where the upper right corner is what's usual, or a place on the diagram.
    x: Option<f64>,
    y: Option<f64>,
}

impl From<Place> for Anchor {
    fn from(p: Place) -> Anchor {
        let x = p.x.unwrap_or(if p.object.is_some() { 1.0 } else { 0.0 });
        Anchor { diagram: p.diagram, draft: p.draft, object: p.object, x, y: p.y.unwrap_or(0.0) }
    }
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NewComment {
    id: Option<Id>,
    anchor: Place,
    #[serde(default)]
    category: Category,
    /// `<@id>` mentions somebody who may look at the landscape.
    text: String,
}

/// What to change. The text only by who wrote it, whether it's resolved by anybody, and the rest by who began it and by who may change the landscape.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
struct CommentFields {
    anchor: Option<Place>,
    category: Option<Category>,
    pinned: Option<bool>,
    resolved: Option<bool>,
    text: Option<String>,
    /// Makes a task of it, or null for none.
    #[serde(deserialize_with = "there")]
    #[schemars(with = "Option<NewTask>")]
    task: Option<Option<NewTask>>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NewReply {
    id: Option<Id>,
    /// `<@id>` mentions somebody who may look at the landscape.
    text: String,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReplyFields {
    text: String,
}

/// A link, and its address if it was made just now.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[allow(dead_code)]
struct GivenLink {
    link: LinkInfo,
    /// Told this once, and kept nowhere. Whoever has it sees what the link shows.
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<String>,
    /// The code for a page that has it in a frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    embed: Option<String>,
}

fn said(db: &Connection, t: &Thread, m: Message) -> Result<Said> {
    let program = db.prepare_cached("SELECT program FROM names WHERE id = ?")?.query_row([&m.user], |r| r.get(0)).optional()?.unwrap_or(false);
    let people = excalidraw_rs::architecture::talk::mentioned(&m.text).into_iter().filter_map(|u| t.people.get(&u).map(|n| (u.clone(), n.clone()))).collect();
    Ok(Said { user: m.user, name: m.name, program, text: m.text, people, time: m.time, edited: m.edited })
}

fn comment(c: &Call, t: Thread) -> Result<Comment> {
    let first = t.messages.first().cloned().ok_or(Error::NotFound)?;
    let (said, last, replies) = (said(&c.s.store.db(), &t, first)?, t.last(), t.messages.len() - 1);
    Ok(Comment { id: t.id, revision: t.revision, anchor: t.anchor, about: t.about, category: t.category, pinned: t.pinned, resolved: t.resolved, resolved_by: t.resolved_by, said, replies, last, task: t.task })
}

/// An answer in a comment. The comment itself is none.
fn reply(c: &Call, t: &Thread, id: &str) -> Result<Reply> {
    let m = t.messages.iter().skip(1).find(|m| m.id == id).ok_or(Error::NotFound)?;
    Ok(Reply { id: m.id.clone(), comment: t.id.clone(), said: said(&c.s.store.db(), t, m.clone())? })
}

/// The landscape and the comment in the address, for somebody who may look at them.
fn thread(c: &Call) -> Result<(Id, Thread)> {
    let (l, id) = (c.id("landscape")?, c.id("comment")?);
    c.may(&l, Right::Browse)?;
    let t = c.s.thread(&l, &id)?;
    Ok((l, t))
}

fn id_or_new(c: &Call, id: Option<Id>) -> Result<Id> {
    id.map_or_else(|| Ok(c.new_id()), |i| checked(&i).map_err(|_| Error::Bad("An id has up to 64 letters, digits, - and _.".into())))
}

/// The address is told this once. Whoever asks again gets the link without it.
fn once(v: serde_json::Value, made: bool) -> Result<Answer> {
    let answer = |v| if made { Answer::made(v) } else { Answer::json(v) };
    let without = serde_json::json!({ "link": v["link"] });
    Ok(Answer::once(answer(v)?, answer(without)?))
}

impl WhichComments {
    fn fits(&self, t: &Thread) -> bool {
        let is = |w: &Option<Id>, x: Option<&Id>| w.as_ref().is_none_or(|w| x == Some(w));
        self.resolved.is_none_or(|r| t.resolved.is_some() == r)
            && self.pinned.is_none_or(|p| t.pinned == p)
            && self.category.is_none_or(|k| t.category == k)
            && is(&self.diagram, Some(&t.anchor.diagram))
            && is(&self.object, t.anchor.object.as_ref())
            && is(&self.draft, t.anchor.draft.as_ref())
            && is(&self.by, t.author())
            && self.mentions.as_ref().is_none_or(|u| t.mentions(u))
            && self.text.as_ref().is_none_or(|w| t.messages.iter().any(|m| plain_name(&m.text).contains(&plain_name(w))))
    }
}

pub fn operations() -> Vec<Operation> {
    vec![
        // --------------------------------------------------------------- comments
        op(Method::GET, "/landscapes/{landscape}/comments", "comments.list", "Lists comments, the newest first").like(&["comments/list"]).query::<WhichComments>().lists::<Comment>()
            .does(|c| {
                let (l, w) = (c.id("landscape")?, c.query::<WhichComments>()?);
                c.may(&l, Right::Browse)?;
                let all: Vec<Thread> = c.s.threads(&l)?.into_iter().filter(|t| w.fits(t)).collect();
                let all = all.into_iter().map(|t| comment(c, t).map(|x| (by_time(x.said.time, &x.id), x)));
                c.page_back(all.collect::<Result<Vec<_>>>()?)
            }),
        op(Method::GET, "/landscapes/{landscape}/comments/{comment}", "comments.get", "Gives a comment").like(&["comments/get"]).gives::<Comment>()
            .does(|c| Answer::json(comment(c, thread(c)?.1)?)),
        op(Method::POST, "/landscapes/{landscape}/comments", "comments.create", "Comments on a diagram or on something that's on it. Whoever is mentioned hears of it").like(&["comments/create"])
            .beside().body::<NewComment>().gives::<Comment>()
            .does(|c| {
                let (l, n) = (c.id("landscape")?, c.body::<NewComment>()?);
                c.may(&l, Right::Comment)?;
                let n = NewThread { id: id_or_new(c, n.id)?, anchor: n.anchor.into(), category: n.category, text: n.text };
                Answer::made(comment(c, c.s.add_thread(&l, &c.key.id, &n)?)?)
            }),
        op(Method::PATCH, "/landscapes/{landscape}/comments/{comment}", "comments.update", "Resolves a comment or opens it again, or changes what it says, where it is, or its category").like(&["comments/update"])
            .beside().body::<CommentFields>().gives::<Comment>()
            .does(|c| {
                let ((l, t), given, n) = (thread(c)?, c.fields::<CommentFields>()?, c.body::<CommentFields>()?);
                let null = |k: &str| given.get(k).is_some_and(serde_json::Value::is_null);
                if null("text") || null("anchor") {
                    return Err(Error::Bad("A comment is always on something, and says something.".into()));
                }
                let usual = |k: &str, v: Option<bool>| v.or(null(k).then_some(false));
                let n = Change {
                    anchor: n.anchor.map(Into::into), category: n.category.or(null("category").then(Category::default)), pinned: usual("pinned", n.pinned), resolved: usual("resolved", n.resolved), text: n.text, task: n.task,
                };
                Answer::json(comment(c, c.s.change_thread(&l, &c.key.id, &t.id, &n)?)?)
            }),
        op(Method::DELETE, "/landscapes/{landscape}/comments/{comment}", "comments.delete", "Deletes a comment with its answers. If others answered, only a key for admins can").like(&["comments/delete"]).beside()
            .does(|c| {
                let (l, t) = thread(c)?;
                c.s.delete_thread(&l, &c.key.id, &t.id)?;
                Ok(Answer::Nothing)
            }),
        op(Method::GET, "/landscapes/{landscape}/readers", "comments.readers", "Lists the people who may look at a landscape, and so can be mentioned").lists::<Reader>()
            .does(|c| {
                let l = c.id("landscape")?;
                c.may(&l, Right::Browse)?;
                c.page(c.s.people_of(&l)?.into_iter().map(|p| (super::call::by_name(&p.name, &p.user), Reader { user: p.user, name: p.name })))
            }),
        // --------------------------------------------------------------- answers
        op(Method::GET, "/landscapes/{landscape}/comments/{comment}/replies", "replies.list", "Lists the answers to a comment, the first one first").like(&["comments/replies/list"]).lists::<Reply>()
            .does(|c| {
                let (_, t) = thread(c)?;
                // several can be from the same moment, and then the order is the one they were given in
                let all = t.messages.iter().enumerate().skip(1).map(|(i, m)| Ok((by_time(m.time, &format!("{i:06}")), reply(c, &t, &m.id)?)));
                c.page(all.collect::<Result<Vec<_>>>()?)
            }),
        op(Method::GET, "/landscapes/{landscape}/comments/{comment}/replies/{reply}", "replies.get", "Gives an answer").like(&["comments/replies/get"]).gives::<Reply>()
            .does(|c| Answer::json(reply(c, &thread(c)?.1, &c.id("reply")?)?)),
        op(Method::POST, "/landscapes/{landscape}/comments/{comment}/replies", "replies.create", "Answers a comment. Who began it and who was mentioned hear of it").like(&["comments/replies/create"])
            .beside().body::<NewReply>().gives::<Reply>()
            .does(|c| {
                let ((l, t), n) = (thread(c)?, c.body::<NewReply>()?);
                let id = id_or_new(c, n.id)?;
                Answer::made(reply(c, &c.s.answer(&l, &c.key.id, &t.id, &id, &n.text)?, &id)?)
            }),
        op(Method::PATCH, "/landscapes/{landscape}/comments/{comment}/replies/{reply}", "replies.update", "Changes what an answer says, which only who gave it can").like(&["comments/replies/update"])
            .beside().body::<ReplyFields>().gives::<Reply>()
            .does(|c| {
                let ((l, t), id, n) = (thread(c)?, c.id("reply")?, c.body::<ReplyFields>()?);
                reply(c, &t, &id)?;
                Answer::json(reply(c, &c.s.edit_message(&l, &c.key.id, &t.id, &id, &n.text)?, &id)?)
            }),
        op(Method::DELETE, "/landscapes/{landscape}/comments/{comment}/replies/{reply}", "replies.delete", "Deletes an answer. One of somebody else only with a key for admins").like(&["comments/replies/delete"]).beside()
            .does(|c| {
                let ((l, t), id) = (thread(c)?, c.id("reply")?);
                reply(c, &t, &id)?;
                c.s.delete_message(&l, &c.key.id, &t.id, &id)?;
                Ok(Answer::Nothing)
            }),
        // --------------------------------------------------------------- links
        op(Method::GET, "/landscapes/{landscape}/links", "links.list", "Lists the links to a landscape, the newest first, without their addresses").needs(Level::Write).lists::<LinkInfo>()
            .does(|c| {
                let l = c.id("landscape")?;
                let on = c.may(&l, Right::Share)?.settings.links;
                c.page_back(c.s.links(&l, on)?.into_iter().map(|k| (by_time(k.created, &k.id), k)))
            }),
        op(Method::GET, "/landscapes/{landscape}/links/{link}", "links.get", "Gives a link without its address, which nobody has any more").like(&["share-link/get"]).needs(Level::Write).gives::<LinkInfo>()
            .does(|c| {
                let l = c.id("landscape")?;
                let on = c.may(&l, Right::Share)?.settings.links;
                Answer::json(c.s.info(c.s.link(&l, &c.id("link")?)?, on)?)
            }),
        op(Method::POST, "/landscapes/{landscape}/links", "links.create", "Makes a link for people without an account. Its address is told this once").like(&["share-link/create"])
            .beside().hides().body::<NewLink>().gives::<GivenLink>()
            .does(|c| {
                let l = c.id("landscape")?;
                let by = c.may(&l, Right::Share)?;
                once(c.s.add_link_as(&c.new_id(), &l, &by, &body(&c.body)?)?, true)
            }),
        op(Method::PATCH, "/landscapes/{landscape}/links/{link}", "links.update", "Changes a link: its name, password, end, how much it shows, or which pages can have it in a frame").like(&["share-link/update"])
            .beside().hides().body::<ChangedLink>().gives::<LinkInfo>()
            .does(|c| {
                let l = c.id("landscape")?;
                let on = c.may(&l, Right::Share)?.settings.links;
                Answer::json(c.s.change_link(&l, &c.id("link")?, on, &body(&c.body)?)?)
            }),
        op(Method::POST, "/landscapes/{landscape}/links/{link}/rotate", "links.rotate", "Gives a link another address, which is told this once, and closes the one before").beside().gives::<GivenLink>()
            .does(|c| {
                let l = c.id("landscape")?;
                let by = c.may(&l, Right::Share)?;
                once(c.s.rotate_link(&l, &c.id("link")?, &by)?, false)
            }),
        op(Method::DELETE, "/landscapes/{landscape}/links/{link}", "links.delete", "Revokes a link for good. Whoever has it open sees nothing any more").like(&["share-link/delete"]).beside()
            .does(|c| {
                let l = c.id("landscape")?;
                c.may(&l, Right::Share)?;
                c.s.revoke_links(&l, Some(&c.id("link")?))?;
                Ok(Answer::Nothing)
            }),
    ]
}
