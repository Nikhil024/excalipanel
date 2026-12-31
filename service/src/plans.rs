//! Plans and bills, for whoever runs a server for others and wants to be paid for it (E08). Without a file with plans none of this is there: no
//! organization has a limit, and nothing on the pages tells of any. The app by itself never has to do with it.
//!
//! What's paid for are people who change things, one by one. Whoever only looks costs nothing. When a trial or a plan ends, everything stays as it
//! is and can be looked at and taken along, only not changed.
//!
//! Money goes through a `Till`. The only one there is so far takes play money.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::keys::people_only;
use crate::orgs::{admin, member_role};
use crate::policy::Role;
use crate::sql::{Connection, OptionalExtension, Row, params};
use crate::{Service, new_id, request};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Added once there were servers with the ones below.
pub const MORE: &str = "ALTER TABLE billers ADD COLUMN manages INTEGER NOT NULL DEFAULT 0;";

pub const TABLES: &str = "
CREATE TABLE subscriptions (
  organization TEXT PRIMARY KEY REFERENCES organizations ON DELETE CASCADE, plan TEXT, editors INTEGER NOT NULL DEFAULT 0, admins INTEGER NOT NULL DEFAULT 0,
  trial_ends INTEGER NOT NULL, began INTEGER, paid_until INTEGER, next TEXT, ends INTEGER NOT NULL DEFAULT 0, card TEXT, failing INTEGER, tried INTEGER
) STRICT;
CREATE TABLE invoices (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL, name TEXT NOT NULL, number INTEGER UNIQUE, key TEXT NOT NULL UNIQUE, time INTEGER NOT NULL,
  currency TEXT NOT NULL, lines TEXT NOT NULL, total INTEGER NOT NULL, paid INTEGER, after TEXT NOT NULL
) STRICT;
CREATE INDEX invoices_of ON invoices (organization, number);
CREATE UNIQUE INDEX invoices_open ON invoices (organization) WHERE paid IS NULL;
CREATE TABLE billers (
  organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE, PRIMARY KEY (organization, user)
) STRICT;
";

const DAY: i64 = 24 * 60 * 60 * 1000;
/// What's paid for at a time.
const PERIOD: i64 = 30 * DAY;
/// How long it goes on if paying doesn't work, and how often that's tried again.
const PATIENCE: i64 = 14 * DAY;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Plan {
    pub key: String,
    pub name: String,
    /// For each person and period, in the smallest coin there is.
    pub editor: i64,
    pub admin: i64,
    /// How many landscapes there can be. As many as one likes if nothing is said.
    #[serde(default)]
    pub landscapes: Option<i64>,
}

/// All that whoever runs the server offers, from a file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Offer {
    pub currency: String,
    pub trial_days: i64,
    /// The cheapest first.
    pub plans: Vec<Plan>,
}

impl Offer {
    pub fn read(text: &str) -> std::result::Result<Offer, String> {
        let o: Offer = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let fine = o.currency.len() == 3 && (0..=365).contains(&o.trial_days) && !o.plans.is_empty()
            && o.plans.iter().enumerate().all(|(i, p)| !p.key.is_empty() && !p.name.is_empty() && p.editor >= 0 && p.admin >= 0 && p.editor.max(p.admin) < 100_000_000 && !o.plans[..i].iter().any(|q| q.key == p.key));
        if fine { Ok(o) } else { Err("each plan needs a key of its own, a name, and prices, and there has to be a currency such as EUR".into()) }
    }
}

/// Whoever takes money.
pub trait Till: Send + Sync + std::fmt::Debug {
    /// What people are told about it.
    fn about(&self) -> &'static str;
    /// Takes an amount. Asked twice for the same invoice, it takes it once.
    /// Nothing else waits for it.
    fn take(&self, card: &str, invoice: &str, amount: i64, currency: &str) -> std::result::Result<(), String>;
}

/// Play money. The card says what happens: `works` or `declined`.
#[derive(Debug)]
pub struct Sandbox;

impl Till for Sandbox {
    fn about(&self) -> &'static str {
        "sandbox"
    }

    fn take(&self, card: &str, _: &str, _: i64, _: &str) -> std::result::Result<(), String> {
        if card == "works" { Ok(()) } else { Err("the card was declined".into()) }
    }
}

/// What an organization has. Nothing if there are no plans here.
#[derive(Clone, Debug, PartialEq)]
struct Sub {
    plan: Option<String>,
    editors: i64,
    admins: i64,
    trial_ends: i64,
    began: Option<i64>,
    paid_until: Option<i64>,
    next: Option<Wanted>,
    ends: bool,
    card: Option<String>,
    failing: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wanted {
    pub plan: String,
    pub editors: i64,
    pub admins: i64,
}

fn sub(db: &Connection, organization: &str) -> Result<Option<Sub>> {
    let q = "SELECT plan, editors, admins, trial_ends, began, paid_until, next, ends, card, failing FROM subscriptions
        WHERE organization = ? AND EXISTS (SELECT 1 FROM about WHERE key = 'plans' AND value = 'on')";
    let read = |r: &Row| Ok(Sub {
        plan: r.get(0)?, editors: r.get(1)?, admins: r.get(2)?, trial_ends: r.get(3)?, began: r.get(4)?, paid_until: r.get(5)?,
        next: r.get::<_, Option<String>>(6)?.and_then(|n| serde_json::from_str(&n).ok()), ends: r.get(7)?, card: r.get(8)?, failing: r.get(9)?,
    });
    Ok(db.prepare_cached(q)?.query_row([organization], read).optional()?)
}

impl Sub {
    fn is_on_trial(&self, now: i64) -> bool {
        self.plan.is_none() && now < self.trial_ends
    }

    fn is_good(&self, now: i64) -> bool {
        // whoever ended it had it until it was over
        let more = if self.ends { 0 } else if self.failing.is_some() { PATIENCE } else { DAY };
        self.is_on_trial(now) || self.paid_until.is_some_and(|p| now < p + more)
    }

    /// The seats that can be taken. If there are to be fewer soon, these count already, or everybody could stay after that.
    fn seats(&self) -> (i64, i64) {
        let n = self.next.as_ref();
        (n.map_or(self.editors, |n| n.editors.min(self.editors)), n.map_or(self.admins, |n| n.admins.min(self.admins)))
    }
}

/// Whether an organization can only be looked at, as nobody pays for it any more.
pub fn is_over(db: &Connection, organization: &str, now: i64) -> Result<bool> {
    Ok(sub(db, organization)?.is_some_and(|s| !s.is_good(now)))
}

/// How many there are who change things, and how many look after it all.
fn used(db: &Connection, organization: &str, but: Option<&str>) -> Result<(i64, i64)> {
    let q = "SELECT count(*) FILTER (WHERE role = 'editor'), count(*) FILTER (WHERE role = 'admin') FROM members WHERE organization = ?1 AND (?2 IS NULL OR user <> ?2)";
    Ok(db.prepare_cached(q)?.query_row(params![organization, but], |r| Ok((r.get(0)?, r.get(1)?)))?)
}

/// Whether there's a place for somebody with a role. Whoever only looks always has one, and in a trial all have.
pub(crate) fn has_seat(db: &Connection, organization: &str, user: &str, role: Role, now: i64) -> Result<bool> {
    let Some(s) = sub(db, organization)?.filter(|s| !s.is_on_trial(now)) else { return Ok(true) };
    let q = "SELECT role FROM members WHERE organization = ? AND user = ?";
    let has: Option<String> = db.prepare_cached(q)?.query_row([organization, user], |r| r.get(0)).optional()?;
    if has.as_deref() == Some(crate::orgs::word(role).as_str()) {
        // they have it already
        return Ok(true);
    }
    let ((editors, admins), most) = (used(db, organization, Some(user))?, s.seats());
    Ok(match role {
        Role::Viewer => true,
        Role::Editor => editors < most.0,
        Role::Admin => admins < most.1,
    })
}

pub(crate) fn needs_seat(db: &Connection, organization: &str, user: &str, role: Role, now: i64) -> Result<()> {
    if has_seat(db, organization, user, role, now)? {
        return Ok(());
    }
    let what = if role == Role::Admin { "admin" } else { "editor" };
    Err(Error::Conflict(format!("There's no seat for another {what}. An admin can add one under Bills. Whoever only looks needs none.")))
}

fn cost(o: &Offer, w: &Wanted) -> Result<(i64, Vec<Value>)> {
    let p = o.plans.iter().find(|p| p.key == w.plan).ok_or_else(|| Error::Bad("There's no such plan.".into()))?;
    let mut lines = vec![];
    for (what, n, each) in [("editors", w.editors, p.editor), ("admins", w.admins, p.admin)] {
        if n > 0 {
            lines.push(json!({ "what": format!("{}: {what}", p.name), "count": n, "each": each, "amount": n * each }));
        }
    }
    Ok((w.editors * p.editor + w.admins * p.admin, lines))
}

/// Part of an amount, for the time that's left of a period.
fn for_rest(amount: i64, left: i64) -> i64 {
    let (a, l, p) = (i128::from(amount), i128::from(left.clamp(0, PERIOD)), i128::from(PERIOD));
    ((a * l + p / 2) / p) as i64
}

impl Service {
    fn offer(&self) -> Result<&Offer> {
        // without plans there's nothing of this
        self.config.plans.as_deref().ok_or(Error::NotFound)
    }

    /// Notes whether there are plans, and has every organization that has none yet begin with a trial.
    pub fn look_at_plans(&self) -> Result<usize> {
        let now = self.now();
        self.store.all(|t| {
            t.execute("INSERT INTO about (key, value) VALUES ('plans', ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value", [if self.config.plans.is_some() { "on" } else { "off" }])?;
            let Some(o) = &self.config.plans else { return Ok(0) };
            let q = "SELECT plan FROM subscriptions WHERE plan IS NOT NULL UNION SELECT next ->> 'plan' FROM subscriptions WHERE next IS NOT NULL";
            for p in t.prepare(q)?.query_map([], |r| r.get::<_, String>(0))? {
                let p = p?;
                if !o.plans.iter().any(|x| x.key == p) {
                    return Err(Error::Broken(format!("somebody has the plan {p}, so it has to stay in EXCALIPANEL_PLANS. Whoever has a plan would be shut out otherwise")));
                }
            }
            Ok(t.execute("INSERT OR IGNORE INTO subscriptions (organization, trial_ends) SELECT id, ? FROM organizations", [now + o.trial_days * DAY])?)
        })
    }

    /// Whether there can be another landscape.
    pub(crate) fn has_room_for(&self, t: &Connection, organization: &str) -> Result<()> {
        let Some(s) = sub(t, organization)? else { return Ok(()) };
        if !s.is_good(self.now()) {
            return Err(Error::NotAllowed(OVER.into()));
        }
        let room = |p: &String| self.config.plans.as_ref()?.plans.iter().find(|x| x.key == *p)?.landscapes;
        let most = [s.plan.as_ref(), s.next.as_ref().map(|n| &n.plan)].into_iter().flatten().filter_map(room).min();
        let n: i64 = t.query_row("SELECT count(*) FROM landscapes WHERE organization = ? AND deleted IS NULL", [organization], |r| r.get(0))?;
        match most {
            Some(m) if n >= m => Err(Error::Conflict(format!("The plan of this organization has room for {m} landscapes. An admin can choose a larger one under Bills."))),
            _ => Ok(()),
        }
    }

    fn may_see_bills(&self, t: &Connection, organization: &str, user: &str) -> Result<bool> {
        let r = member_role(t, organization, user)?;
        let named: Option<bool> = t.query_row("SELECT manages FROM billers WHERE organization = ? AND user = ?", [organization, user], |r| r.get(0)).optional()?;
        if r == Role::Admin || named.is_some() { Ok(r == Role::Admin || named == Some(true)) } else { Err(Error::NotAllowed("Only an admin, or somebody they named for that, sees bills.".into())) }
    }

    /// What an organization has, what there is, and all invoices. For its admins, and for whoever they named for it.
    pub fn bills(&self, organization: &str, user: &str) -> Result<Value> {
        let o = self.offer()?;
        let db = self.store.db();
        let changes = self.may_see_bills(&db, organization, user)?;
        let s = sub(&db, organization)?.ok_or(Error::NotFound)?;
        let (now, (editors, admins)) = (self.now(), used(&db, organization, None)?);
        let state = if s.is_on_trial(now) { "trial" } else if !s.is_good(now) { "over" } else if s.failing.is_some() { "failing" } else if s.ends { "ending" } else { "paid" };
        let mut q = db.prepare_cached("SELECT id, number, time, currency, lines, total, paid FROM invoices WHERE organization = ? AND paid IS NOT NULL ORDER BY number DESC")?;
        let invoices: Vec<Value> = q.query_map([organization], |r| {
            Ok(json!({ "id": r.get::<_, String>(0)?, "number": r.get::<_, i64>(1)?, "time": r.get::<_, i64>(2)?, "currency": r.get::<_, String>(3)?, "lines": serde_json::from_str::<Value>(&r.get::<_, String>(4)?).unwrap_or_default(), "total": r.get::<_, i64>(5)?, "paid": r.get::<_, i64>(6)? }))
        })?.collect::<rusqlite::Result<_>>()?;
        let mut q = db.prepare_cached("SELECT user, manages FROM billers WHERE organization = ? ORDER BY user")?;
        let billers: Vec<(Id, bool)> = q.query_map([organization], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        let managers: Vec<&Id> = billers.iter().filter(|b| b.1).map(|b| &b.0).collect();
        Ok(json!({
            "till": self.config.till.about(), "offer": o, "state": state, "plan": s.plan, "seats": { "editors": s.editors, "admins": s.admins }, "used": { "editors": editors, "admins": admins },
            "trialEnds": s.trial_ends, "paidUntil": s.paid_until, "next": s.next, "ends": s.ends, "hasCard": s.card.is_some(), "invoices": invoices, "mayChange": changes, "mayName": member_role(&db, organization, user)? == Role::Admin,
            "billers": billers.iter().map(|b| &b.0).collect::<Vec<_>>(), "managers": managers,
        }))
    }

    fn change_bills<T>(&self, organization: &str, user: &str, f: impl FnOnce(&Connection, Sub, &Offer) -> Result<T>) -> Result<T> {
        let o = self.offer()?.clone();
        let done = self.store.all(|t| {
            if !self.may_see_bills(t, organization, user)? {
                return Err(Error::NotAllowed("You can look at the bills. Only an admin, or somebody they named to look after these, changes something.".into()));
            }
            people_only(t, user, "Only a person decides what's paid for.")?;
            f(t, sub(t, organization)?.ok_or(Error::NotFound)?, &o)
        })?;
        self.hub.rights_changed(organization, None);
        Ok(done)
    }

    /// Who also sees bills, whatever their role is, and which of them look after these too. They can't do anything else by that, nor name others.
    pub fn name_billers(&self, organization: &str, user: &str, all: &[Id], managers: &[Id]) -> Result<()> {
        self.change_bills(organization, user, |t, _, _| {
            admin(t, organization, user)?;
            t.execute("DELETE FROM billers WHERE organization = ?", [organization])?;
            for u in all {
                // whoever isn't in there has nothing to look for in there
                let q = "INSERT OR IGNORE INTO billers (organization, user, manages) SELECT organization, user, ? FROM members WHERE organization = ? AND user = ?";
                if t.execute(q, params![managers.contains(u), organization, u])? == 0 {
                    return Err(Error::Bad("Only somebody who's in the organization can be named.".into()));
                }
            }
            request::detail("people", json!(all));
            request::detail("managers", json!(managers));
            Ok(())
        })
    }

    pub fn set_card(&self, organization: &str, user: &str, card: &str) -> Result<()> {
        if card.is_empty() || card.len() > 200 {
            return Err(Error::Bad("The card is missing.".into()));
        }
        self.change_bills(organization, user, |t, _, _| {
            t.execute("UPDATE subscriptions SET card = ?, tried = NULL WHERE organization = ?", params![card, organization])?;
            Ok(())
        })?;
        self.renew().map(drop)
    }

    /// Chooses a plan and how many seats. What costs more is there at once, and is paid for the rest of the period. What costs less begins with
    /// the next one.
    pub fn choose_plan(&self, organization: &str, user: &str, w: &Wanted) -> Result<()> {
        let now = self.now();
        let open = self.change_bills(organization, user, |t, s, o| {
            let (new, lines) = cost(o, w)?;
            if w.admins < 1 || w.editors < 0 || w.admins + w.editors > 100_000 {
                return Err(Error::Bad("There has to be a seat for one admin at least.".into()));
            }
            let (editors, admins) = used(t, organization, None)?;
            if w.editors < editors || w.admins < admins {
                return Err(Error::Conflict(format!("There are {editors} editors and {admins} admins. Have some of them only look first, or take more seats.")));
            }
            let most = o.plans.iter().find(|p| p.key == w.plan).and_then(|p| p.landscapes);
            let n: i64 = t.query_row("SELECT count(*) FROM landscapes WHERE organization = ? AND deleted IS NULL", [organization], |r| r.get(0))?;
            if most.is_some_and(|m| n > m) {
                return Err(Error::Conflict(format!("There are {n} landscapes, and that plan has room for {}.", most.unwrap_or_default())));
            }
            if s.card.is_none() {
                return Err(Error::Conflict("Say how you pay first.".into()));
            }
            request::detail("plan", json!(w));
            let running = s.plan.clone().filter(|_| s.paid_until.is_some_and(|p| now < p)).zip(s.paid_until);
            if let Some((plan, until)) = running {
                let old = cost(o, &Wanted { plan, editors: s.editors, admins: s.admins })?.0;
                if new <= old {
                    t.execute("UPDATE subscriptions SET next = ?, ends = 0 WHERE organization = ?", params![json!(w).to_string(), organization])?;
                    return Ok(None);
                }
                let more = for_rest(new - old, until - now);
                let line = json!({ "what": format!("More from now on, until the end of the {} days that are paid", PERIOD / DAY), "count": 1, "each": more, "amount": more });
                return self.bill(t, organization, &new_id(), vec![line], more, &After { plan: w.clone(), until, began: None }, now).map(Some);
            }
            // whoever went on without paying pays for that, too
            let from = s.paid_until.filter(|_| s.plan.is_some() && s.is_good(now)).unwrap_or(now);
            self.bill(t, organization, &new_id(), lines, new, &After { plan: w.clone(), until: from + PERIOD, began: Some(from) }, now).map(Some)
        })?;
        match open {
            Some(id) => self.settle_invoice(&id),
            None => Ok(()),
        }
    }

    /// Doesn't go on after what's paid for. That can be thought better of until then.
    pub fn end_plan(&self, organization: &str, user: &str, ends: bool) -> Result<()> {
        self.change_bills(organization, user, |t, s, _| {
            if s.plan.is_none() {
                return Err(Error::Conflict("There's no plan yet.".into()));
            }
            request::detail("ends", ends);
            t.execute("UPDATE subscriptions SET ends = ? WHERE organization = ?", params![ends, organization])?;
            Ok(())
        })
    }

    /// Notes that something is to be paid, and what's to be once it is. Only then is anybody asked for money, so that whatever is cut off, it's
    /// known what was asked for, and asked for again under the same name.
    #[allow(clippy::too_many_arguments)]
    fn bill(&self, t: &Connection, organization: &str, key: &str, lines: Vec<Value>, total: i64, after: &After, now: i64) -> Result<Id> {
        let o = self.offer()?;
        let id = new_id();
        let q = "INSERT INTO invoices (id, organization, name, key, time, currency, lines, total, after) SELECT ?1, ?2, name, ?3, ?4, ?5, ?6, ?7, ?8 FROM organizations WHERE id = ?2";
        t.execute(q, params![id, organization, key, now, o.currency, json!(lines).to_string(), total, serde_json::to_string(after)?]).map_err(|e| match e.sqlite_error_code() {
            Some(rusqlite::ErrorCode::ConstraintViolation) => Error::Conflict("Something is being paid just now. Try it again in a minute.".into()),
            _ => e.into(),
        })?;
        Ok(id)
    }

    /// Takes the money for an invoice, while nobody else has to wait for that, and has it count.
    fn settle_invoice(&self, id: &str) -> Result<()> {
        let (organization, key, total, currency, after, card) = {
            let db = self.store.db();
            let q = "SELECT i.organization, i.key, i.total, i.currency, i.after, s.card FROM invoices i JOIN subscriptions s ON s.organization = i.organization WHERE i.id = ? AND i.paid IS NULL";
            let found = db.query_row(q, [id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?, r.get::<_, Option<String>>(5)?))).optional()?;
            let Some(f) = found else { return Ok(()) };
            f
        };
        let after: After = serde_json::from_str(&after)?;
        let taken = if total > 0 { self.config.till.take(card.as_deref().unwrap_or_default(), &key, total, &currency) } else { Ok(()) };
        let now = self.now();
        self.store.all(|t| {
            if taken.is_err() {
                // it has no number yet, so none is missing
                t.execute("DELETE FROM invoices WHERE id = ? AND paid IS NULL", [id])?;
                return Ok(());
            }
            let q = "UPDATE invoices SET paid = ?1, number = (SELECT coalesce(max(number), 0) + 1 FROM invoices) WHERE id = ?2 AND paid IS NULL";
            if t.execute(q, params![now, id])? == 1 {
                let q = "UPDATE subscriptions SET plan = ?1, editors = ?2, admins = ?3, paid_until = ?4, began = coalesce(?5, began), next = NULL, ends = 0, failing = NULL, tried = NULL WHERE organization = ?6";
                t.execute(q, params![after.plan.plan, after.plan.editors, after.plan.admins, after.until, after.began, organization])?;
            }
            Ok(())
        })?;
        self.hub.rights_changed(&organization, None);
        taken.map_err(|e| Error::Conflict(format!("It couldn't be paid: {e}. Nothing was changed.")))
    }

    /// Begins the next period where one is over. However often this is asked for, each is paid once.
    pub fn renew(&self) -> Result<usize> {
        let Some(o) = &self.config.plans else { return Ok(0) };
        let now = self.now();
        // what was cut off while it was paid
        let open: Vec<Id> = {
            let db = self.store.db();
            db.prepare_cached("SELECT id FROM invoices WHERE paid IS NULL AND time < ?")?.query_map([now - 5 * 60 * 1000], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        for id in open {
            if let Err(e) = self.settle_invoice(&id) {
                eprintln!("an invoice that was left open: {e}");
            }
        }
        let due: Vec<Id> = {
            let db = self.store.db();
            let q = "SELECT organization FROM subscriptions WHERE plan IS NOT NULL AND ends = 0 AND paid_until <= ?1 AND paid_until > ?1 - ?2 AND (tried IS NULL OR tried <= ?1 - ?3)";
            db.prepare_cached(q)?.query_map([now, PATIENCE, DAY], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        for organization in &due {
            let open = self.store.all(|t| {
                let Some(s) = sub(t, organization)? else { return Ok(None) };
                let Some(until) = s.paid_until.filter(|u| *u <= now) else { return Ok(None) };
                let mut w = s.next.clone().or(s.plan.clone().map(|plan| Wanted { plan, editors: s.editors, admins: s.admins })).ok_or(Error::NotFound)?;
                // whoever is there is paid for, and what's there fits, whatever was chosen once
                let (editors, admins) = used(t, organization, None)?;
                (w.editors, w.admins) = (w.editors.max(editors), w.admins.max(admins));
                let n: i64 = t.query_row("SELECT count(*) FROM landscapes WHERE organization = ? AND deleted IS NULL", [organization], |r| r.get(0))?;
                if o.plans.iter().find(|p| p.key == w.plan).and_then(|p| p.landscapes).is_some_and(|m| n > m) {
                    w.plan = s.plan.clone().unwrap_or(w.plan);
                }
                let (total, lines) = cost(o, &w)?;
                self.bill(t, organization, &format!("{organization}/{until}"), lines, total, &After { plan: w, until: until + PERIOD, began: None }, now).map(Some)
            });
            let done = open.and_then(|id| id.map_or(Ok(()), |id| self.settle_invoice(&id)));
            if let Err(e) = done {
                let q = "UPDATE subscriptions SET failing = coalesce(failing, ?1), tried = ?1 WHERE organization = ?2";
                self.store.db().execute(q, params![now, organization])?;
                eprintln!("a plan that couldn't be paid: {e}");
            }
            self.hub.rights_changed(organization, None);
        }
        Ok(due.len())
    }
}

/// What an organization has once an invoice is paid.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct After {
    plan: Wanted,
    until: i64,
    began: Option<i64>,
}

pub(crate) const OVER: &str = "The plan of this organization is over, so everything can be looked at and exported, but not changed. Nothing is lost. An admin can choose a plan under Bills.";

pub fn routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/bills", get(look))
        .route("/organizations/{o}/bills/plan", put(choose).delete(stop))
        .route("/organizations/{o}/bills/plan/keep", post(go_on))
        .route("/organizations/{o}/bills/card", put(card))
        .route("/organizations/{o}/bills/people", put(people))
}

async fn look(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || s.bills(&o, &me.user).map(Json)).await
}

async fn choose(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(w): Json<Wanted>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        s.choose_plan(&o, &me.user, &w)?;
        s.bills(&o, &me.user).map(Json)
    }).await
}

async fn stop(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.end_plan(&o, &me.user, true)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn go_on(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.end_plan(&o, &me.user, false)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Card {
    card: String,
}

async fn card(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(c): Json<Card>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.set_card(&o, &me.user, &c.card)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Named {
    people: Vec<Id>,
    /// Those of them who choose the plan and how it's paid as well.
    #[serde(default)]
    managers: Vec<Id>,
}

async fn people(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(n): Json<Named>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.name_billers(&o, &me.user, &n.people, &n.managers)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rest_of_a_period_costs_its_part() {
        assert_eq!((for_rest(1000, PERIOD), for_rest(1000, PERIOD / 2), for_rest(1000, 0), for_rest(1, PERIOD / 2), for_rest(999, PERIOD / 3)), (1000, 500, 0, 1, 333));
    }

    #[test]
    fn offers_are_looked_at() {
        let fine = r#"{"currency":"EUR","trialDays":14,"plans":[{"key":"a","name":"A","editor":900,"admin":900,"landscapes":3}]}"#;
        assert_eq!(Offer::read(fine).unwrap().plans[0].landscapes, Some(3));
        for bad in [fine.replace("900,\"admin", "-1,\"admin"), fine.replace("EUR", "EURO"), fine.replace("\"key\":\"a\"", "\"key\":\"\""), fine.replace("}]", "}],\"x\":1"), "{}".into()] {
            assert!(Offer::read(&bad).is_err(), "{bad}");
        }
    }
}
