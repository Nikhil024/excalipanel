//! What's known of the request that's being answered, wherever that's needed: who asks, how they signed in, and what's to be written into the
//! log about it. It goes along with the work into other threads, by `carried`. What the server does by itself has none.

use crate::identity::Me;
use excalidraw_rs::architecture::Id;
use serde_json::{Map, Value};
use std::cell::RefCell;
use std::sync::{Arc, Mutex, OnceLock};

/// What asks if it isn't a person.
#[derive(Clone, Debug)]
pub struct Program {
    pub id: Id,
    pub organization: Id,
}

/// Somebody with a link, who has no account here.
#[derive(Clone, Debug, Default)]
pub struct Guest {
    /// If they had to say who they are.
    pub email: Option<String>,
}

#[derive(Default)]
pub struct Request {
    /// Where it comes from, as far as that's known.
    pub address: String,
    pub time: i64,
    pub me: OnceLock<Me>,
    pub program: OnceLock<Program>,
    pub guest: OnceLock<Guest>,
    pub notes: Mutex<Notes>,
}

/// What whoever does it knows better than whoever writes it down.
#[derive(Clone, Default)]
pub struct Notes {
    pub organization: Option<Id>,
    pub landscape: Option<Id>,
    /// What it was done to: what kind that is, its id, and its name.
    pub target: Option<(&'static str, Id, String)>,
    pub details: Map<String, Value>,
    /// It's in the log already, together with what was done.
    pub written: bool,
    /// Something else than usual, such as looking where one usually changes something.
    pub action: Option<&'static str>,
    /// It was refused, although that isn't to be seen by the status of the answer.
    pub denied: bool,
}

tokio::task_local! {
    static OF_TASK: Arc<Request>;
}
thread_local! {
    static OF_THREAD: RefCell<Option<Arc<Request>>> = const { RefCell::new(None) };
}

pub fn now() -> Option<Arc<Request>> {
    OF_THREAD.with(|t| t.borrow().clone()).or_else(|| OF_TASK.try_with(Arc::clone).ok())
}

/// Answers something as this request.
pub async fn within<T>(r: Arc<Request>, f: impl Future<Output = T>) -> T {
    OF_TASK.scope(r, f).await
}

/// Takes the request along to wherever `f` is run.
pub fn carried<T>(f: impl FnOnce() -> T) -> impl FnOnce() -> T {
    let r = now();
    move || as_part_of(r, f)
}

/// Has `f` be a part of a request, or of none.
pub fn as_part_of<T>(r: Option<Arc<Request>>, f: impl FnOnce() -> T) -> T {
    struct Back(Option<Arc<Request>>);
    impl Drop for Back {
        fn drop(&mut self) {
            OF_THREAD.with(|t| *t.borrow_mut() = self.0.take());
        }
    }
    let _back = Back(OF_THREAD.with(|t| t.replace(r)));
    f()
}

/// Notes something for the log.
pub fn note(f: impl FnOnce(&mut Notes)) {
    if let Some(r) = now() {
        f(&mut r.notes.lock().unwrap_or_else(|e| e.into_inner()));
    }
}

/// Notes a detail for the log. Never one that lets anybody in, such as a password.
pub fn detail(name: &str, v: impl Into<Value>) {
    note(|n| drop(n.details.insert(name.into(), v.into())));
}

/// Whether whoever asks came only by the single sign-on of an organization. Then they're somebody in there, and nobody elsewhere.
pub fn is_alone() -> bool {
    now().and_then(|r| r.me.get().map(|m| m.alone)).unwrap_or(false)
}
