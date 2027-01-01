//! Links that open a shared landscape in the app, such as `excalipanel://open?server=https%3A%2F%2Fdiagrams.example.com&landscape=x`.
//! Any page can have one, so nothing is sent anywhere because of a link alone unless somebody is signed in there already.

use super::tidy_address;
use std::path::{Path, PathBuf};

const BEGINS: &str = "excalipanel:";

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub server: String,
    /// Empty if it's about a board.
    pub landscape: String,
    pub board: Option<String>,
    /// What people said there, if it's about that.
    pub thread: Option<String>,
    /// The object that it's about.
    pub object: Option<String>,
}

fn decoded(s: &str) -> Option<String> {
    let mut out = vec![];
    let mut b = s.bytes();
    while let Some(c) = b.next() {
        out.push(match c {
            b'%' => (char::from(b.next()?).to_digit(16)? * 16 + char::from(b.next()?).to_digit(16)?) as u8,
            c => c,
        });
    }
    String::from_utf8(out).ok()
}

pub fn is_link(p: &Path) -> bool {
    p.to_str().is_some_and(|p| p.starts_with(BEGINS))
}

/// What the app was started with, as it's told to one that runs already.
pub fn absolute(p: &Path) -> PathBuf {
    if is_link(p) { p.into() } else { std::path::absolute(file(p)).unwrap_or(p.into()) }
}

/// Some desktops give the address of a file instead of its path.
pub fn file(p: &Path) -> PathBuf {
    let path = p.to_str().and_then(|p| p.strip_prefix("file://")).filter(|p| p.starts_with('/')).and_then(decoded);
    path.map_or_else(|| p.into(), Into::into)
}

/// Nothing if it isn't one that makes sense.
pub fn read(s: &str) -> Option<Link> {
    let (what, asked) = s.strip_prefix(BEGINS)?.trim_start_matches('/').split_once('?')?;
    if what.trim_end_matches('/') != "open" {
        return None;
    }
    let get = |k: &str| asked.split('&').find_map(|p| decoded(p.strip_prefix(k)?.strip_prefix('=')?));
    let id = |s: String| Some(s).filter(|s| !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
    let board = get("board").and_then(id);
    let landscape = if board.is_some() { String::new() } else { id(get("landscape")?)? };
    Some(Link { server: tidy_address(&get("server")?).ok()?, landscape, board, thread: get("thread").and_then(id), object: get("object").and_then(id) })
}

#[test]
fn links_are_read() {
    let l = read("excalipanel://open?server=https%3A%2F%2Fa.example.com%2F&landscape=x-1").unwrap();
    assert_eq!((l.server.as_str(), l.landscape.as_str(), l.thread), ("https://a.example.com", "x-1", None));
    let l = read("excalipanel://open?server=https%3A%2F%2Fa.example.com&landscape=x&object=shop_1").unwrap();
    assert_eq!(l.object.as_deref(), Some("shop_1"));
    let l = read("excalipanel://open?server=https%3A%2F%2Fa.example.com&board=b_1").unwrap();
    assert_eq!((l.landscape.as_str(), l.board.as_deref()), ("", Some("b_1")));
    for bad in [
        "excalipanel://open?server=http%3A%2F%2Fa.example.com&landscape=x", "excalipanel://open?server=https%3A%2F%2Fa.example.com&landscape=..%2Fme",
        "excalipanel://open?landscape=x", "excalipanel://delete?server=https%3A%2F%2Fa.example.com&landscape=x", "excalipanel://open?server=https%3A%2F%2Fa%40b.example&landscape=x",
        "excalipanel://open?server=https%3A%2F%2Fa.example.com&board=..%2Fme", "https://a.example.com", "excalipanel://open?server=%ZZ&landscape=x", "excalipanel://open?server=file%3A%2F%2F%2Fetc&landscape=x",
    ] {
        assert_eq!(read(bad), None, "{bad}");
    }
    assert_eq!(file(Path::new("file:///home/ann/a%20b.excalidraw")), Path::new("/home/ann/a b.excalidraw"));
    assert_eq!(file(Path::new("/home/ann/100%.excalidraw")), Path::new("/home/ann/100%.excalidraw"));
    assert_eq!(absolute(Path::new("excalipanel://open?x")), Path::new("excalipanel://open?x"));
}
