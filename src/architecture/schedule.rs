//! When to keep a version by itself: once a week, at the user's own time. A week in which the app never ran is made up for
//! the next time it does, but only once however many went by, as nothing can have changed in between.

use super::Project;
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, NaiveTime, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Schedule {
    pub on: bool,
    /// From Monday, which is 0.
    pub weekday: u32,
    pub hour: u32,
    /// The day of the last one that's done, as in 2026-12-25. Days before it are over, whatever the clock says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Schedule {
    fn default() -> Self {
        Schedule { on: false, weekday: 4, hour: 17, last: None, extra: Map::new() }
    }
}

const DAY: &str = "%Y-%m-%d";

impl Schedule {
    /// The day a time belongs to, which begins at the hour of the schedule on its weekday.
    fn day_before<Z: TimeZone>(&self, now: &DateTime<Z>) -> NaiveDate {
        let today = now.date_naive();
        let back = (today.weekday().num_days_from_monday() + 7 - self.weekday % 7) % 7;
        let day = today - Days::new(back.into());
        let early = back == 0 && now.time() < self.time();
        if early { day - Days::new(7) } else { day }
    }

    fn time(&self) -> NaiveTime {
        NaiveTime::from_hms_opt(self.hour.min(23), 0, 0).expect("it's an hour")
    }

    /// Turns it on or off, or to another time. What's before now isn't made up for.
    pub fn begin<Z: TimeZone>(&mut self, now: &DateTime<Z>) {
        self.last = Some(self.day_before(now).format(DAY).to_string());
    }

    /// The day whose version is still to be made, if there's one.
    pub fn due<Z: TimeZone>(&self, now: &DateTime<Z>) -> Option<String> {
        let day = self.day_before(now).format(DAY).to_string();
        // written like this they compare as days do
        (self.on && self.last.as_ref().is_none_or(|l| *l < day)).then_some(day)
    }

    /// When the next one is made. An hour that the clock skips in spring is taken to be the one after it.
    pub fn next<Z: TimeZone>(&self, now: &DateTime<Z>) -> Option<DateTime<Z>> {
        let mut day = self.day_before(now) + Days::new(7);
        // the clock may have been set back since
        if let Some(l) = self.last.as_ref().and_then(|l| NaiveDate::parse_from_str(l, DAY).ok()) {
            while day <= l {
                day = day + Days::new(7);
            }
        }
        let at = |h: u32| now.timezone().from_local_datetime(&day.and_hms_opt((self.hour + h).min(23), 0, 0)?).earliest();
        self.on.then(|| at(0).or_else(|| at(1))).flatten()
    }
}

/// The versions that were made by themselves have this in `extra`, with the day they're for.
pub const FOR: &str = "scheduled";

/// The last one that was made by itself.
pub fn last_of(p: &Project) -> Option<i64> {
    p.versions.iter().filter(|v| v.extra.contains_key(FOR)).map(|v| v.time).max()
}

pub fn now() -> DateTime<Local> {
    Local::now()
}
