//! What goes wrong, as it's told to whoever asked. What it was inside is only for the log.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use excalidraw_rs::architecture::shared::{Overlap, Refusal};
use excalidraw_rs::architecture::{Error as Wrong, Id};
use serde_json::json;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// Nobody is signed in, or not any more.
    SignIn,
    /// It isn't there, or it isn't for whoever asks. Which one of the two isn't told.
    NotFound,
    /// They may see that it's there, but not do this.
    NotAllowed(String),
    /// They're in the organization, but have to come in by its single sign-on first.
    Sso(Id),
    /// The organization can't be opened from where they are.
    Place,
    /// What was sent makes no sense.
    Bad(String),
    /// It can't be done as things are.
    Conflict(String),
    /// A model can't be like this.
    Wrong(Wrong),
    /// Others changed the same.
    Both(Vec<Overlap>),
    /// So much was changed since that it has to be loaded again.
    Behind,
    TooMany,
    /// The same is being done just now, and takes longer than anybody waits.
    Busy,
    /// The key that everything is encrypted with can't be had.
    Locked,
    /// The database is somewhere else, and can't be reached. Has why for the log.
    Away(String),
    /// Something here is broken. Has what for the log.
    Broken(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<Refusal> for Error {
    fn from(r: Refusal) -> Self {
        match r {
            Refusal::Wrong(e) => Error::Wrong(e),
            Refusal::Both(l) => Error::Both(l),
        }
    }
}

impl From<Wrong> for Error {
    fn from(e: Wrong) -> Self {
        Error::Wrong(e)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        let why = format!("the database: {e}");
        if crate::sql::is_away(&e) { Error::Away(why) } else { Error::Broken(why) }
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Broken(format!("JSON: {e}"))
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Broken(format!("a file: {e}"))
    }
}

impl Error {
    /// The status, a word for programs, and a sentence for people.
    pub fn told(&self) -> (StatusCode, &'static str, String) {
        let s = |s: &str| s.to_string();
        match self {
            Error::SignIn => (StatusCode::UNAUTHORIZED, "sign-in", s("Sign in first.")),
            Error::NotFound => (StatusCode::NOT_FOUND, "not-found", s("This isn't there, or it isn't for you.")),
            Error::NotAllowed(m) => (StatusCode::FORBIDDEN, "not-allowed", m.clone()),
            Error::Sso(_) => (StatusCode::FORBIDDEN, "sso", s("This organization needs its single sign-on. Sign in with that first.")),
            Error::Place => (StatusCode::FORBIDDEN, "place", s("This can't be opened from where you are. The organization has said from where it can be.")),
            Error::Bad(m) => (StatusCode::BAD_REQUEST, "bad-request", m.clone()),
            Error::Conflict(m) => (StatusCode::CONFLICT, "conflict", m.clone()),
            Error::Wrong(e) => (StatusCode::UNPROCESSABLE_ENTITY, "wrong", e.message.clone()),
            Error::Both(_) => (StatusCode::CONFLICT, "both", s("Somebody else changed the same.")),
            Error::Behind => (StatusCode::GONE, "behind", s("Too much was changed since. Load it again.")),
            Error::TooMany => (StatusCode::TOO_MANY_REQUESTS, "too-many", s("Too many at once. Try again in a while.")),
            Error::Busy => (StatusCode::SERVICE_UNAVAILABLE, "busy", s("The same is still being done. Ask again in a moment.")),
            Error::Locked => (StatusCode::SERVICE_UNAVAILABLE, "locked", s("The data of this server is locked, as its key can't be had just now. Nothing is lost. Ask whoever runs the server.")),
            // whether something was kept isn't known if it was being done just then
            Error::Away(_) => (StatusCode::SERVICE_UNAVAILABLE, "away", s("The database of this server can't be reached just now. Ask again in a moment.")),
            Error::Broken(_) => (StatusCode::INTERNAL_SERVER_ERROR, "broken", s("Something went wrong on the server. Nothing was changed.")),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Error::Broken(e) | Error::Away(e) => f.write_str(e),
            e => f.write_str(&e.told().2),
        }
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        if let Error::Broken(e) | Error::Away(e) = &self {
            eprintln!("error: {e}");
        }
        let (status, code, message) = self.told();
        let mut v = json!({ "error": code, "message": message });
        match self {
            Error::Wrong(e) => v["wrong"] = json!(e),
            Error::Both(l) => v["both"] = json!(l),
            Error::Sso(o) => (v["signIn"], v["organization"]) = (json!(format!("/sign-in/saml/{o}")), json!(o)),
            _ => {}
        }
        (status, Json(v)).into_response()
    }
}

/// An id that came from outside. Whatever it is, it's only ever looked up.
pub fn checked(id: &str) -> Result<Id> {
    let fine = !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
    if fine { Ok(id.into()) } else { Err(Error::NotFound) }
}
