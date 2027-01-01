//! Boards: free drawings beside the landscapes of an organization, or in one. A key that's for some landscapes only gets to those that are in these.

use super::call::{by_name, by_time};
use super::{Answer, Call, Operation, op};
use crate::boards::{BoardInfo, NewBoard};
use crate::error::Result;
use crate::keys::Meter;
use axum::http::Method;
use excalidraw_rs::architecture::{Id, plain_name};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichBoards {
    /// Words in the name.
    text: Option<String>,
    /// Only those in this landscape.
    landscape: Option<Id>,
    /// Only those in this folder.
    folder: Option<String>,
    /// `name`, or `changed` for what was changed last first. By name if nothing is said.
    sort: Option<Sort>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum Sort {
    Name,
    Changed,
}

/// An empty one, or one with a drawing.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewBoardFields {
    name: String,
    /// Such as `Workshops / Spring`.
    #[serde(default)]
    folder: String,
    /// The landscape that it goes into. Without one it's beside all of them.
    #[serde(default)]
    landscape: Option<Id>,
    /// Whether it's only for those who are named, and for admins. Only a key for admins can see it after that.
    #[serde(default)]
    closed: bool,
    /// What's in an Excalidraw file, with its images.
    #[serde(default)]
    drawing: Option<Value>,
}

fn board(c: &Call) -> Result<Answer> {
    let b = c.s.board_info(&c.id("board")?, &c.key.id)?;
    let r = b.revision;
    Ok(Answer::json(b)?.of_revision(r))
}

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/boards", "boards.list", "Lists the boards that the key is for").query::<WhichBoards>().lists::<BoardInfo>().does(|c| {
            let w: WhichBoards = c.query()?;
            let wanted = plain_name(&w.text.unwrap_or_default());
            let all = c.s.boards(&c.key.organization, &c.key.id, false)?;
            let all = all.into_iter().filter(|b| plain_name(&b.name).contains(&wanted) && w.landscape.as_ref().is_none_or(|l| b.landscape.as_ref() == Some(l)) && w.folder.as_ref().is_none_or(|f| b.folder == *f));
            match w.sort {
                Some(Sort::Changed) => c.page_back(all.map(|b| (by_time(b.changed, &b.id), b))),
                _ => c.page(all.map(|b| (by_name(&b.name, &b.id), b))),
            }
        }),
        op(Method::POST, "/boards", "boards.create", "Adds a board: an empty one, or with an Excalidraw drawing").counts_as(Meter::Import).most(64).body::<NewBoardFields>().gives::<BoardInfo>().does(|c| {
            let n: NewBoardFields = c.body()?;
            let id = c.s.new_board(&c.key.organization, &c.key.id, &NewBoard { request: c.new_id(), name: n.name, folder: n.folder, landscape: n.landscape, closed: n.closed, drawing: n.drawing, from: None })?;
            let b = c.s.board_info(&id, &c.key.id)?;
            let r = b.revision;
            Ok(Answer::made(b)?.of_revision(r))
        }),
        op(Method::GET, "/boards/{board}", "boards.get", "Gives a board, without what's drawn on it").gives::<BoardInfo>().does(board),
        op(Method::GET, "/boards/{board}/drawing", "boards.drawing", "Gives what's on a board as an Excalidraw file, with its images. Objects of landscapes are boxes with their names")
            .counts_as(Meter::Export).gives_file(&["application/json"]).does(|c| {
                let (name, text) = c.s.board_file(&c.id("board")?, &c.key.id)?;
                Ok(Answer::file("application/json", &format!("{name}.excalidraw"), text.into_bytes()))
            }),
        op(Method::DELETE, "/boards/{board}", "boards.delete", "Takes a board away from everybody. It needs a key for admins, or the one that made it. For 30 days people can have it back").does(|c| {
            c.s.delete_board(&c.id("board")?, &c.key.id)?;
            Ok(Answer::Nothing)
        }),
    ]
}
