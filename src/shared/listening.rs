//! Listens to what a server tells, for as long as something is open: what landscapes and boards have in common. Each says what it asks for, and
//! what it does with what it's told.

use super::wire;
use super::{Account, Asked, Trouble, trouble};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

/// The server says something each 20 seconds. If it doesn't for this long, the connection is only half there.
const SILENCE: Duration = Duration::from_secs(50);

/// Whether it's to go on, and whether somebody is in a hurry.
#[derive(Clone, Default)]
pub(super) struct Signs {
    pub ended: Arc<AtomicBool>,
    /// Something to try at once, instead of after a while.
    pub hurry: Arc<AtomicBool>,
}

impl Signs {
    pub fn is_over(&self) -> bool {
        self.ended.load(Ordering::Relaxed)
    }

    /// Waits longer and longer, but not if somebody is in a hurry.
    pub async fn wait(&self, times: u32) {
        let until = Instant::now() + Duration::from_millis(500 * 2u64.pow(times.min(6)));
        while Instant::now() < until && !self.is_over() && !self.hurry.swap(false, Ordering::Relaxed) {
            wire::rest(Duration::from_millis(50)).await;
        }
    }
}

pub(super) enum End {
    SignedOut,
    NoAccess,
    Offline(String),
}

pub(super) trait Listens {
    fn account(&self) -> &Account;
    fn signs(&self) -> &Signs;
    /// What's asked first, and then the address of what's listened to, below `/api`.
    fn begin(&self) -> impl Future<Output = Result<String, Trouble>>;
    fn event(&self, name: &str, data: &str) -> impl Future<Output = Result<(), Trouble>>;
    fn ends(&self, e: End);
}

pub(super) fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Listens until something goes wrong, and tells what.
async fn listen<L: Listens>(l: &L, heard: &Mutex<Instant>) -> Result<(), Trouble> {
    let url = format!("{}/api{}", l.account().server, l.begin().await?);
    let away = |e: String| Trouble::Away(format!("The server can't be reached: {e}"));
    let mut lines = match wire::listen(&Asked { account: l.account(), method: "GET", url, body: None }).await.map_err(away)? {
        Ok(l) => l,
        Err((status, said)) => return Err(trouble(status, &said)),
    };
    let (mut name, mut data) = (String::new(), String::new());
    while let Some(line) = lines.next().await {
        let line = line.map_err(away)?;
        *held(heard) = Instant::now();
        if l.signs().is_over() {
            return Ok(());
        }
        if let Some(n) = line.strip_prefix("event:") {
            name = n.trim().into();
        } else if let Some(d) = line.strip_prefix("data:") {
            data.push_str(d.strip_prefix(' ').unwrap_or(d));
        } else if line.is_empty() && !name.is_empty() {
            l.event(&std::mem::take(&mut name), &std::mem::take(&mut data)).await?;
        }
    }
    Err(away("it ended".into()))
}

/// Goes on trying until it's over, or until there's nothing to listen to any more.
pub(super) async fn keep_listening<L: Listens + Send + Sync + 'static>(l: &Arc<L>) {
    let mut failed = 0;
    while !l.signs().is_over() {
        let heard = Arc::new(Mutex::new(Instant::now()));
        let (t, h) = (l.clone(), heard.clone());
        let began = Instant::now();
        let end = wire::unless(move || async move { listen(&*t, &h).await }, || {
            if l.signs().is_over() {
                return Some(Ok(()));
            }
            (held(&heard).elapsed() > SILENCE).then(|| Err(Trouble::Away("The server went silent".into())))
        }).await;
        if began.elapsed() > Duration::from_secs(30) {
            failed = 0;
        }
        match end {
            Ok(()) => return,
            Err(Trouble::SignedOut) => return l.ends(End::SignedOut),
            Err(Trouble::NotThere) => return l.ends(End::NoAccess),
            Err(Trouble::Away(e)) if e.is_empty() => {}
            Err(e) => {
                l.ends(End::Offline(e.to_string()));
                l.signs().wait(failed).await;
                failed += 1;
            }
        }
    }
}
