//! What the server does by itself.

use crate::error::{Error, Result};
use crate::{Service, backups, store};
use excalidraw_rs::architecture::{Id, Schedule};
use rusqlite::params;
use std::sync::Arc;
use std::time::Duration;

const DAY: i64 = 24 * 60 * 60 * 1000;

impl Service {
    /// Keeps the weekly versions that are due. However many do this at once, each is made once.
    pub fn keep_due(&self) -> Result<usize> {
        let time = chrono::DateTime::from_timestamp_millis(self.now()).unwrap_or_default().with_timezone(&chrono::Local);
        let all: Vec<Id> = {
            let db = self.store.db();
            let mut q = db.prepare_cached("SELECT id FROM landscapes WHERE deleted IS NULL")?;
            q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        let mut made = 0;
        for l in all {
            let plan = self.hub.find(&l, "schedule", 0, |p| serde_json::to_value(&p.schedule).unwrap_or_default())?;
            let due = serde_json::from_value::<Option<Schedule>>(plan)?.and_then(|s| s.due(&time));
            let Some(day) = due else { continue };
            if !self.claim(&l, &day)? {
                continue;
            }
            let done = self.hub.by_itself(&l, |s| {
                s.keep_due(&time, |d| format!("Weekly, {d}"));
                Ok(())
            });
            match done {
                Ok(_) => {
                    self.store.db().execute("UPDATE due SET done = 1 WHERE landscape = ? AND day = ?", params![l, day])?;
                    made += 1;
                }
                Err(e) => {
                    // so that it's tried again
                    self.store.db().execute("DELETE FROM due WHERE landscape = ? AND day = ?", params![l, day])?;
                    eprintln!("the weekly version of {l}: {e}");
                }
            }
        }
        Ok(made)
    }

    /// Whether whoever asks is the first one to do something for a day.
    pub fn claim(&self, landscape: &str, day: &str) -> Result<bool> {
        Ok(self.store.db().execute("INSERT OR IGNORE INTO due (landscape, day, done) VALUES (?, ?, 0)", params![landscape, day])? == 1)
    }

    /// Deletes for good what was deleted 30 days ago.
    pub fn forget(&self) -> Result<usize> {
        Ok(self.store.db().execute("DELETE FROM landscapes WHERE deleted < ?", [self.now() - 30 * DAY])?)
    }
}

/// Does all of it now and then, for as long as the server runs.
pub async fn run(s: Arc<Service>) {
    tokio::spawn(crate::mail::run(s.clone()));
    let mut last_backup = 0;
    loop {
        let t = s.clone();
        let done = tokio::task::spawn_blocking(move || -> Result<i64> {
            t.keep_due()?;
            t.forget()?;
            // each by itself, so that one that goes wrong doesn't keep the others from being done
            type Job = (&'static str, fn(&Service) -> Result<usize>);
            let others: [Job; 6] = [
                ("comments", Service::mail_notices),
                ("teams", Service::mend_teams), ("requests to join", Service::remind), ("domains", Service::look_at_domains),
                ("activity", Service::fold_activity), ("what's settled", Service::forget_settled),
            ];
            for (what, f) in others {
                if let Err(e) = f(&t) {
                    eprintln!("{what}: {e}");
                }
            }
            t.hub.tidy();
            if let Some(dir) = t.config.backups.clone().filter(|_| t.now() - last_backup >= DAY) {
                backups::keep(&t.store, &dir, t.now(), backups::KEPT)?;
                return Ok(t.now());
            }
            Ok(last_backup)
        });
        match done.await.map_err(|e| Error::Broken(e.to_string())).and_then(|r| r) {
            Ok(b) => last_backup = b,
            Err(e) => eprintln!("what's done by itself: {e}"),
        }
        tokio::time::sleep(Duration::from_secs(60)).await;
    }
}

/// How much is in a landscape, to compare two copies of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Counts {
    pub seq: u64,
    pub objects: usize,
    pub connections: usize,
    pub diagrams: usize,
    pub versions: usize,
    pub drafts: usize,
    pub journal: usize,
    /// The print of everything but the images, and of each of these.
    pub print: String,
    pub images: Vec<(Id, String)>,
}

pub fn counts(s: &store::Store, landscape: &str, seq: Option<u64>) -> Result<Counts> {
    let (p, seq) = match seq {
        Some(n) => s.landscape_at(landscape, n)?,
        None => s.landscape(landscape)?,
    };
    Ok(Counts {
        seq,
        objects: p.model.objects.len(),
        connections: p.model.connections.len(),
        diagrams: p.model.diagrams.len(),
        versions: p.versions.len(),
        drafts: p.drafts.len(),
        journal: p.journal.len(),
        print: store::digest(&store::to_json(&p)?),
        images: s.image_prints(landscape)?,
    })
}
