//! What the server does by itself.

use crate::error::Result;
use crate::sql::params;
use crate::{Service, backups, store};
use excalidraw_rs::architecture::{Id, Schedule};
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
            // one that's damaged doesn't keep the others from theirs
            match self.keep_due_of(&l, &time) {
                Ok(n) => made += usize::from(n),
                Err(e) => eprintln!("the weekly version of {l}: {e}"),
            }
        }
        Ok(made)
    }

    fn keep_due_of(&self, l: &str, time: &chrono::DateTime<chrono::Local>) -> Result<bool> {
        let plan = self.hub.find(l, "schedule", 0, |p| serde_json::to_value(&p.schedule).unwrap_or_default())?;
        let Some(day) = serde_json::from_value::<Option<Schedule>>(plan)?.and_then(|s| s.due(time)) else { return Ok(false) };
        if !self.claim(l, &day)? {
            return Ok(false);
        }
        let done = self.hub.by_itself(l, |s| {
            s.keep_due(time, |d| format!("Weekly, {d}"));
            Ok(())
        });
        // so that it's tried again if it wasn't made
        let q = if done.is_ok() { "UPDATE due SET done = 1 WHERE landscape = ? AND day = ?" } else { "DELETE FROM due WHERE landscape = ? AND day = ?" };
        self.store.db().execute(q, params![l, day])?;
        done.map(|_| true)
    }

    /// Whether whoever asks is the first one to do something for a day.
    pub fn claim(&self, landscape: &str, day: &str) -> Result<bool> {
        Ok(self.store.db().execute("INSERT OR IGNORE INTO due (landscape, day, done) VALUES (?, ?, 0)", params![landscape, day])? == 1)
    }

    /// Makes the backup of the day, if there's a folder for it.
    pub fn back_up(&self) -> Result<usize> {
        let Some(dir) = self.config.backups.as_ref().filter(|d| backups::is_due(d, self.now())) else { return Ok(0) };
        backups::keep(&self.store, dir, self.now(), backups::KEPT)?;
        Ok(1)
    }

    /// Deletes for good what was deleted 30 days ago.
    pub fn forget(&self) -> Result<usize> {
        Ok(self.store.db().execute("DELETE FROM landscapes WHERE deleted < ?", [self.now() - 30 * DAY])?)
    }
}

/// Does all of it now and then, for as long as the server runs.
pub async fn run(s: Arc<Service>) {
    tokio::spawn(crate::mail::run(s.clone()));
    tokio::spawn(crate::hooks::run(s.clone()));
    tokio::spawn(crate::broken::run(s.clone()));
    tokio::spawn(crate::running::run(s.clone()));
    tokio::spawn(crate::dashboards::run(s.clone()));
    let t = s.clone();
    tokio::spawn(async move { crate::stream::send(t, true).await });
    // by itself, as the rest can take long and this mustn't wait for it
    let t = s.clone();
    tokio::spawn(async move {
        while t.config.key.is_some() {
            let u = t.clone();
            if let Ok(Err(e)) = tokio::task::spawn_blocking(move || u.look_at_key()).await {
                eprintln!("the key of the data: {e}");
            }
            tokio::time::sleep(Duration::from_secs(if t.store.is_locked() { 10 } else { 45 })).await;
        }
    });
    loop {
        if s.store.is_locked() {
            tokio::time::sleep(Duration::from_secs(10)).await;
            continue;
        }
        crate::v1::jobs::go_on(&s);
        let t = s.clone();
        let done = tokio::task::spawn_blocking(move || {
            // each by itself, so that one that goes wrong doesn't keep the others from being done
            type Job = (&'static str, fn(&Service) -> Result<usize>);
            let all: [Job; 25] = [
                ("plans", Service::renew),
                ("names of organizations", Service::look_at_hosts),
                ("backups", Service::back_up), ("trying a backup out", Service::rehearse_now_and_then), ("telling of an update", Service::remind_of_release), ("weekly versions", Service::keep_due), ("what's deleted", Service::forget), ("boards that are deleted", Service::forget_boards), ("comments", Service::mail_notices),
                ("followers", Service::tell_followers), ("tasks", Service::remind_of_tasks), ("mail of what's followed", Service::mail_tidings), ("what was told", Service::forget_tidings), ("digests", Service::send_digests),
                ("teams", Service::mend_teams), ("requests to join", Service::remind), ("domains", Service::look_at_domains),
                ("activity", Service::fold_activity), ("what keys asked for", Service::keep_meters), ("assistants", Service::forget_assistants), ("what's settled", Service::forget_settled),
                ("results", Service::forget_jobs), ("the log", Service::forget_audit), ("identity providers", Service::look_at_providers), ("their certificates", Service::tell_of_certificates),
            ];
            for (what, f) in all {
                if let Err(e) = f(&t) {
                    eprintln!("{what}: {e}");
                }
            }
            t.hub.tidy();
            t.boards.tidy();
        });
        if let Err(e) = done.await {
            eprintln!("what's done by itself: {e}");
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
