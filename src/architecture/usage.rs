//! What this user pinned, opened and changed, on this computer. It's kept apart from the projects, so that looking at
//! something doesn't change it.

use super::Id;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many of the last ones are remembered.
const LAST: usize = 30;
/// How many days are counted one by one. What's older is only in the total.
const DAYS: usize = 90;

/// A day, counted from the first of January 1970, where the user is.
pub type Day = i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Range {
    Today,
    Yesterday,
    /// The last seven days, with today.
    Week,
    /// The last thirty.
    Month,
    #[default]
    All,
}

impl Range {
    fn has(self, day: Day, today: Day) -> bool {
        match self {
            Range::Today => day == today,
            Range::Yesterday => day == today - 1,
            Range::Week => (today - 6..=today).contains(&day),
            Range::Month => (today - 29..=today).contains(&day),
            Range::All => true,
        }
    }
}

/// How often each thing was opened or changed.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally {
    days: BTreeMap<Day, BTreeMap<Id, u32>>,
    before: BTreeMap<Id, u32>,
    /// The last ones, latest first, with the time in milliseconds.
    last: Vec<(Id, i64)>,
}

impl Tally {
    pub fn add(&mut self, id: &str, day: Day, time: i64) {
        *self.days.entry(day).or_default().entry(id.into()).or_default() += 1;
        while self.days.len() > DAYS {
            for (id, n) in self.days.pop_first().map(|d| d.1).unwrap_or_default() {
                *self.before.entry(id).or_default() += n;
            }
        }
        self.last.retain(|l| l.0 != id);
        self.last.insert(0, (id.into(), time));
        self.last.truncate(LAST);
    }

    pub fn count(&self, id: &str, range: Range, today: Day) -> u32 {
        let days = self.days.iter().filter(|(d, _)| range.has(**d, today)).filter_map(|(_, m)| m.get(id)).sum::<u32>();
        days + if range == Range::All { self.before.get(id).copied().unwrap_or(0) } else { 0 }
    }

    /// Those with the most, and how many.
    pub fn top(&self, range: Range, today: Day) -> Vec<(Id, u32)> {
        let mut all: BTreeMap<&Id, u32> = BTreeMap::new();
        for id in self.days.values().flat_map(|m| m.keys()).chain(self.before.keys()) {
            all.entry(id).or_insert_with(|| self.count(id, range, today));
        }
        let mut l: Vec<(Id, u32)> = all.into_iter().filter(|(_, n)| *n > 0).map(|(id, n)| (id.clone(), n)).collect();
        l.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        l
    }

    /// The last day on which something was counted, as far as days are still known one by one.
    pub fn last_day(&self, id: &str) -> Option<Day> {
        self.days.iter().rev().find(|(_, m)| m.contains_key(id)).map(|(d, _)| *d)
    }

    pub fn last(&self) -> &[(Id, i64)] {
        &self.last
    }
}

/// All of it for one project. The ids are those of diagrams and of flows.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Usage {
    pub pins: Vec<Id>,
    /// What AI apps call things, for those that the project doesn't have yet. See `proposal::kept_name`.
    pub found: BTreeMap<String, Id>,
    pub opened: Tally,
    pub changed: Tally,
    /// Whether an import isn't to be offered any more while there's little in it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub no_import_offer: bool,
    /// Where the repositories of the project are on this computer, by their ids. That's never in the project.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub folders: BTreeMap<Id, String>,
}

impl Usage {
    pub fn toggle_pin(&mut self, id: &str) {
        if self.pins.iter().any(|p| p == id) {
            self.pins.retain(|p| p != id);
        } else {
            self.pins.push(id.into());
        }
    }

    /// Puts a pinned one before another, or at the end.
    pub fn move_pin(&mut self, id: &str, before: Option<&str>) {
        if !self.pins.iter().any(|p| p == id) || before == Some(id) {
            return;
        }
        self.pins.retain(|p| p != id);
        let at = before.and_then(|b| self.pins.iter().position(|p| p == b)).unwrap_or(self.pins.len());
        self.pins.insert(at, id.into());
    }
}
