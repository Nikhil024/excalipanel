//! What was brought where and when, what's live now, and four numbers about how that goes. `docs/architecture/releases-and-reviews.md` has the formulas.
//!
//! A release is something that happened, and no part of the model: versions, proposals and going back leave it alone. In a file they're a list
//! beside the model, and on a server a table of their own, so that no change of a landscape has to carry them along.

use super::ownership::owners;
use super::{Id, Model, ObjectKind, plain_name};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// How many a file has at most. All of them are read and written with it each time.
pub const MOST_IN_FILE: usize = 2000;
/// How many things one can be about.
pub const MOST_OBJECTS: usize = 50;
const DAY: i64 = 24 * 60 * 60 * 1000;

fn unset<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum ReleaseStatus {
    Planned,
    /// It's being brought there just now.
    UnderWay,
    #[default]
    Live,
    /// It didn't work there.
    Failed,
    /// It was live, and what was there before took its place again.
    TakenBack,
}

impl ReleaseStatus {
    pub const ALL: [ReleaseStatus; 5] = [ReleaseStatus::Planned, ReleaseStatus::UnderWay, ReleaseStatus::Live, ReleaseStatus::Failed, ReleaseStatus::TakenBack];

    /// Whether it came to an end, so that it counts.
    pub fn is_over(self) -> bool {
        matches!(self, ReleaseStatus::Live | ReleaseStatus::Failed | ReleaseStatus::TakenBack)
    }

    /// Whether people used it, if only for a while.
    pub fn was_live(self) -> bool {
        matches!(self, ReleaseStatus::Live | ReleaseStatus::TakenBack)
    }

    /// Whether something had to be put right after it.
    pub fn went_wrong(self) -> bool {
        matches!(self, ReleaseStatus::Failed | ReleaseStatus::TakenBack)
    }
}

/// Where it's known from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum ReportedBy {
    #[default]
    Hand,
    /// Another program with a key.
    Api,
    Github,
    Gitlab,
}

/// Something of the model with the name it had then, for when it's gone.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Named {
    pub id: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub name: String,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

impl Named {
    pub fn of(id: impl Into<Id>, name: impl Into<String>) -> Self {
        Named { id: id.into(), name: name.into(), extra: Map::new() }
    }
}

/// Something that was brought to where it runs, or is about to be. All times are in milliseconds since 1970.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub id: Id,
    pub version: String,
    /// The systems, apps or stores that it brings.
    pub objects: Vec<Named>,
    pub environment: Named,
    /// Always written, as whoever reads it elsewhere shouldn't have to know what it is without it.
    #[serde(default)]
    pub status: ReleaseStatus,
    /// When it went live or failed. When it began if it's under way, and for when it's meant if it's planned.
    pub time: i64,
    /// When it was taken back.
    #[serde(default, skip_serializing_if = "unset")]
    pub back: Option<i64>,
    #[serde(default, skip_serializing_if = "unset")]
    pub notes: String,
    /// Who or what told of it.
    #[serde(default, skip_serializing_if = "unset")]
    pub author: String,
    #[serde(default)]
    pub source: ReportedBy,
    /// What it was made from.
    #[serde(default, skip_serializing_if = "unset")]
    pub commit: String,
    /// When that was.
    #[serde(default, skip_serializing_if = "unset")]
    pub committed: Option<i64>,
    /// Where there's more about it.
    #[serde(default, skip_serializing_if = "unset")]
    pub url: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

/// The first field of a release that can't be, with what's wrong. `time` is now.
pub fn trouble(r: &Release, time: i64) -> Option<(&'static str, String)> {
    let long = |s: &str, most: usize| s.chars().count() > most;
    let odd = |s: &str| s.chars().any(char::is_control);
    // before the year 2000 nobody had this, and nobody plans for ten years
    let when = |t: i64| !(946_684_800_000..=time.saturating_add(3650 * DAY)).contains(&t);
    let no = |field, m: &str| Some((field, m.to_string()));
    match r {
        r if r.version.trim().is_empty() => no("version", "It needs a version."),
        r if long(&r.version, 100) || odd(&r.version) => no("version", "The version has up to 100 letters and signs in one line."),
        r if r.objects.is_empty() => no("objects", "Say what was brought: a system, an app or a store."),
        r if r.objects.len() > MOST_OBJECTS => Some(("objects", format!("It can bring {MOST_OBJECTS} things at most."))),
        r if r.environment.id.is_empty() => no("environment", "Say to which environment."),
        r if when(r.time) => no("time", "The time can't be right."),
        r if r.status != ReleaseStatus::Planned && r.time > time.saturating_add(DAY) => no("time", "Only what's planned is in the future."),
        r if r.back.is_some() && r.status != ReleaseStatus::TakenBack => no("back", "Only what was taken back has a time for that."),
        r if r.back.is_some_and(|b| when(b) || b < r.time) => no("back", "It can't be taken back before it was live."),
        r if r.committed.is_some_and(when) => no("committed", "The time of the commit can't be right."),
        r if long(&r.notes, 10_000) => no("notes", "The notes have up to 10,000 letters."),
        r if long(&r.commit, 200) || odd(&r.commit) => no("commit", "The commit has up to 200 letters in one line."),
        r if long(&r.author, 200) || odd(&r.author) => no("author", "Who told of it has up to 200 letters in one line."),
        r if !r.url.is_empty() && (long(&r.url, 2000) || odd(&r.url) || !(r.url.starts_with("https://") || r.url.starts_with("http://"))) => no("url", "The address begins with https:// or http://."),
        _ => None,
    }
}

/// Whether something can be brought anywhere.
pub fn can_go(m: &Model, id: &str) -> bool {
    m.objects.get(id).is_some_and(|o| o.kind.runs())
}

/// What somebody means by a word: an id, a name that programs know it by, or its own name if there's only one. It can stand behind what it's in, as in
/// `Shop / Web`. The mistake is a sentence.
pub fn find_object(m: &Model, word: &str) -> Result<Named, String> {
    let word = word.trim();
    let named = |o: &super::Object| Named::of(o.id.clone(), o.name.clone());
    if let Some(o) = m.objects.get(word) {
        return if o.kind.runs() { Ok(named(o)) } else { Err(format!("“{}” isn't a system, an app or a store.", o.name)) };
    }
    let all = || m.objects.values().filter(|o| o.kind.runs());
    let known: Vec<_> = all().filter(|o| o.handles.iter().any(|h| h == word)).collect();
    let tidy = |s: &str| s.split('/').map(plain_name).collect::<Vec<_>>().join("/");
    let wanted = tidy(word);
    let known = if known.is_empty() { all().filter(|o| plain_name(&o.name) == plain_name(word) || tidy(&m.path_of(&o.id)) == wanted).collect() } else { known };
    let short: String = word.chars().take(100).collect();
    match &known[..] {
        [o] => Ok(named(o)),
        [] => Err(format!("There's no system, app or store “{short}”.")),
        l => Err(format!("There are {} called “{short}”. Say it with what it's in, or by its id: {}.", l.len(), l.iter().take(5).map(|o| format!("{} ({})", m.path_of(&o.id), o.id)).collect::<Vec<_>>().join(", "))),
    }
}

/// The same for an environment.
pub fn find_environment(m: &Model, word: &str) -> Result<Named, String> {
    let word = word.trim();
    let named = |e: &super::Environment| Named::of(e.id.clone(), e.name.clone());
    if let Some(e) = m.environments.get(word) {
        return Ok(named(e));
    }
    let known: Vec<_> = m.environments.values().filter(|e| plain_name(&e.name) == plain_name(word)).collect();
    match &known[..] {
        [e] => Ok(named(e)),
        [] if m.environments.is_empty() => Err("This landscape has no environments yet. Make one on the page Environments.".into()),
        [] => Err(format!("There's no environment “{}”. There's: {}.", word.chars().take(100).collect::<String>(), m.environments_in_order().iter().take(20).map(|e| e.name.clone()).collect::<Vec<_>>().join(", "))),
        _ => Err(format!("There are several environments called “{}”. Use its id.", word.chars().take(100).collect::<String>())),
    }
}

/// Where people use things, by its name. If none is called that, the first one.
pub fn main_environment(m: &Model) -> Option<Id> {
    let all = m.environments_in_order();
    let is = |n: &str| plain_name(n).split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w, "live" | "prod" | "production" | "produktion" | "prd"));
    all.iter().find(|e| is(&e.name)).or(all.first()).map(|e| e.id.clone())
}

/// What an object is brought along with: itself, what it's in, and what's in it.
pub fn along_with(m: &Model, object: &str) -> HashSet<Id> {
    let mut out: HashSet<Id> = m.above(object).into_iter().map(|o| o.id.clone()).collect();
    out.insert(object.into());
    out.extend(m.objects.values().filter(|o| o.kind.runs() && m.is_within(&o.id, object)).map(|o| o.id.clone()));
    out
}

/// What a team owns of what can be brought, with what's in that and has no owner of its own.
pub fn of_team(m: &Model, team: &str) -> HashSet<Id> {
    m.objects.values().filter(|o| o.kind.runs() && owners(m, o).0.iter().any(|t| *t == team)).map(|o| o.id.clone()).collect()
}

// ------------------------------------------------------------------------ what's live

/// What there is of one thing in one environment. These are places in the list that it was asked for with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct There {
    /// The last one that's live.
    pub live: Option<usize>,
    /// How many other versions of it went live elsewhere for the first time after this one did. So it's behind.
    pub behind: usize,
    /// One that's being brought there now.
    pub coming: Option<usize>,
    /// The last one if it didn't work, so that what's live is what was there before.
    pub failed: Option<usize>,
}

/// What's where, by the object and the environment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Whereabouts(pub HashMap<Id, BTreeMap<Id, There>>);

impl Whereabouts {
    pub fn of(all: &[Release]) -> Whereabouts {
        let mut out: HashMap<Id, BTreeMap<Id, There>> = HashMap::new();
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.sort_by_key(|i| (all[*i].time, all[*i].created, *i));
        // when each version of something was live for the first time, wherever
        let mut first: HashMap<&str, HashMap<&str, usize>> = HashMap::new();
        for i in order {
            let r = &all[i];
            for o in &r.objects {
                let at = out.entry(o.id.clone()).or_default().entry(r.environment.id.clone()).or_default();
                match r.status {
                    ReleaseStatus::Planned => {}
                    ReleaseStatus::UnderWay => at.coming = Some(i),
                    ReleaseStatus::Live => *at = There { live: Some(i), ..Default::default() },
                    ReleaseStatus::Failed | ReleaseStatus::TakenBack => (at.failed, at.coming) = (Some(i), None),
                }
                if r.status == ReleaseStatus::Live {
                    let known = first.entry(&o.id).or_default();
                    let n = known.len();
                    known.entry(r.version.trim()).or_insert(n);
                }
            }
        }
        for (o, l) in &mut out {
            let Some(known) = first.get(o.as_str()) else { continue };
            // a version that's nowhere any more isn't what anybody waits for
            let mut there: Vec<usize> = l.values().filter_map(|t| known.get(all[t.live?].version.trim()).copied()).collect();
            there.sort_unstable();
            there.dedup();
            for t in l.values_mut() {
                if let Some(n) = t.live.and_then(|i| known.get(all[i].version.trim())) {
                    t.behind = there.iter().filter(|x| *x > n).count();
                }
            }
        }
        Whereabouts(out)
    }

    pub fn at(&self, object: &str, environment: &str) -> There {
        self.0.get(object).and_then(|l| l.get(environment)).copied().unwrap_or_default()
    }

    /// The same, or what's known of the nearest that it's in if nothing brought it by itself.
    pub fn with_above(&self, m: &Model, object: &str, environment: &str) -> There {
        let own = self.at(object, environment);
        if own != There::default() {
            return own;
        }
        m.above(object).iter().map(|o| self.at(&o.id, environment)).find(|t| *t != There::default()).unwrap_or_default()
    }

    /// The objects that there's something of and that are still there, by what they're in.
    pub fn objects(&self, m: &Model) -> Vec<Id> {
        let mut all: Vec<&Id> = self.0.keys().filter(|o| can_go(m, o)).collect();
        all.sort_by_cached_key(|o| (plain_name(&m.path_of(o)), (*o).clone()));
        all.into_iter().cloned().collect()
    }
}

// -------------------------------------------------------------------------- the four

/// For how long back it's asked, in weeks, so that there are as many weekends in each. It's shown in as many parts.
pub const SPANS: [(i64, usize); 4] = [(4, 7), (13, 13), (26, 13), (52, 13)];

/// What the numbers are about.
#[derive(Clone, Debug)]
pub struct About {
    pub environment: Id,
    /// Only what brought one of these. Nothing for everything.
    pub objects: Option<HashSet<Id>>,
    pub until: i64,
    /// One of `SPANS`.
    pub weeks: i64,
}

/// Why there's no number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Missing {
    /// Nobody told of any release there, now or before.
    NoReleases,
    /// There was none in this time.
    NoneInTime,
    /// None of them says when its commit was made.
    NoCommits,
    /// Nothing went wrong, so nothing had to be put right.
    NothingFailed,
    /// What went wrong isn't put right yet.
    NotRightYet,
}

/// The numbers for one time.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Counted {
    pub from: i64,
    pub until: i64,
    /// How many came to an end, whatever that was.
    pub ended: usize,
    /// How many of these went live.
    pub live: usize,
    /// How many failed or were taken back.
    pub wrong: usize,
    /// From the commit until it was live, in the middle, and how many say that.
    pub lead: Option<i64>,
    pub lead_of: usize,
    /// From going wrong until it was right again, in the middle, and how many are.
    pub mended: Option<i64>,
    pub mended_of: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Numbers {
    pub whole: Counted,
    /// The same time in parts, the first one first.
    pub parts: Vec<Counted>,
    /// How many days are counted for how often it was. There are less than asked for if nobody told of anything before that.
    pub days: f64,
    /// The first that's known of there.
    pub since: Option<i64>,
}

impl Numbers {
    /// How many went live in a week.
    pub fn often(&self) -> Result<f64, Missing> {
        match self.since {
            None => Err(Missing::NoReleases),
            Some(_) => Ok(self.whole.live as f64 * 7.0 / self.days),
        }
    }

    /// Milliseconds from the commit until it's live.
    pub fn lead(&self) -> Result<i64, Missing> {
        self.some()?;
        if self.whole.live == 0 {
            return Err(Missing::NoneInTime);
        }
        self.whole.lead.ok_or(Missing::NoCommits)
    }

    /// The part that failed or was taken back, from 0 to 1.
    pub fn wrong(&self) -> Result<f64, Missing> {
        self.some()?;
        Ok(self.whole.wrong as f64 / self.whole.ended as f64)
    }

    /// Milliseconds from going wrong until it's right again.
    pub fn mended(&self) -> Result<i64, Missing> {
        self.some()?;
        if self.whole.wrong == 0 {
            return Err(Missing::NothingFailed);
        }
        self.whole.mended.ok_or(Missing::NotRightYet)
    }

    fn some(&self) -> Result<(), Missing> {
        match (self.since, self.whole.ended) {
            (None, _) => Err(Missing::NoReleases),
            (_, 0) => Err(Missing::NoneInTime),
            _ => Ok(()),
        }
    }
}

/// The one in the middle, or what's between the two that are.
pub fn median(mut l: Vec<i64>) -> Option<i64> {
    l.sort_unstable();
    let n = l.len();
    match n {
        0 => None,
        n if n % 2 == 1 => Some(l[n / 2]),
        n => Some(l[n / 2 - 1] / 2 + l[n / 2] / 2 + (l[n / 2 - 1] % 2 + l[n / 2] % 2) / 2),
    }
}

/// When it was right again after a release that went wrong: it was taken back, or all that it was to bring went live after it, by itself or with
/// what it's in.
fn right_again(m: &Model, live: &HashMap<&str, Vec<i64>>, r: &Release) -> Option<i64> {
    let after = |o: &str| {
        let one = |id: &str| live.get(id).and_then(|l| l.get(l.partition_point(|t| *t <= r.time)).copied());
        std::iter::once(one(o)).chain(m.above(o).iter().map(|a| one(&a.id))).flatten().min()
    };
    let again = r.objects.iter().map(|o| after(&o.id)).collect::<Option<Vec<i64>>>().and_then(|l| l.into_iter().max());
    [r.back.filter(|b| *b >= r.time), again].into_iter().flatten().min()
}

/// How often something goes live, how long that takes, how much of it goes wrong, and how long until that's right again.
pub fn numbers(m: &Model, all: &[Release], a: &About) -> Numbers {
    let there: Vec<&Release> = all.iter().filter(|r| r.environment.id == a.environment && r.status.is_over()).collect();
    let mut live: HashMap<&str, Vec<i64>> = HashMap::new();
    for r in there.iter().filter(|r| r.status == ReleaseStatus::Live) {
        r.objects.iter().for_each(|o| live.entry(&o.id).or_default().push(r.time));
    }
    live.values_mut().for_each(|l| l.sort_unstable());
    let about = |r: &&&Release| a.objects.as_ref().is_none_or(|l| r.objects.iter().any(|o| l.contains(&o.id)));
    let some: Vec<&&Release> = there.iter().filter(about).filter(|r| r.time <= a.until).collect();
    let since = some.iter().map(|r| r.time).min();
    let from = a.until.saturating_sub(a.weeks.clamp(1, 520) * 7 * DAY);
    let count = |from: i64, until: i64| {
        let mut c = Counted { from, until, ..Default::default() };
        let (mut lead, mut mended) = (vec![], vec![]);
        for r in some.iter().filter(|r| r.time > from && r.time <= until) {
            c.ended += 1;
            c.live += usize::from(r.status.was_live());
            // a commit that's younger than what it's in says nothing
            lead.extend(r.committed.filter(|t| r.status.was_live() && *t <= r.time).map(|t| r.time.saturating_sub(t)));
            if r.status.went_wrong() {
                c.wrong += 1;
                mended.extend(right_again(m, &live, r).map(|t| t.saturating_sub(r.time)));
            }
        }
        (c.lead_of, c.mended_of) = (lead.len(), mended.len());
        (c.lead, c.mended) = (median(lead), median(mended));
        c
    };
    let n = SPANS.iter().find(|s| s.0 == a.weeks).map_or(13, |s| s.1);
    let step = (a.until - from) / n as i64;
    let parts = (0..n as i64).map(|i| count(from + i * step, if i + 1 == n as i64 { a.until } else { from + (i + 1) * step })).collect();
    // whoever began to tell of these last month didn't do nothing before. A week is the least, as one on the first day isn't one each day
    let begun = since.unwrap_or(from).max(from);
    let days = (a.until.saturating_sub(begun) as f64 / DAY as f64).max(7.0);
    Numbers { whole: count(from, a.until), parts, days, since }
}

// ------------------------------------------------------------------------- lists

/// What's looked for in the list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wanted {
    pub text: String,
    pub environment: Option<Id>,
    pub status: Option<ReleaseStatus>,
    pub object: Option<Id>,
    pub team: Option<Id>,
}

impl Wanted {
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.environment.is_none() && self.status.is_none() && self.object.is_none() && self.team.is_none()
    }

    /// The places of those that fit, the last one first.
    pub fn of(&self, m: &Model, all: &[Release]) -> Vec<usize> {
        let words = plain_name(&self.text);
        let object = self.object.as_ref().map(|o| along_with(m, o));
        let team = self.team.as_ref().map(|t| of_team(m, t));
        let name = |n: &Named| m.objects.get(&n.id).map_or_else(|| n.name.clone(), |o| m.path_of(&o.id));
        let has = |l: &Option<HashSet<Id>>, r: &Release| l.as_ref().is_none_or(|l| r.objects.iter().any(|o| l.contains(&o.id)));
        let says = |r: &Release| words.is_empty() || plain_name(&format!("{} {} {} {} {}", r.version, r.objects.iter().map(name).collect::<Vec<_>>().join(" "), r.notes, r.author, r.commit)).contains(&words);
        let mut out: Vec<usize> = (0..all.len()).filter(|i| {
            let r = &all[*i];
            self.environment.as_ref().is_none_or(|e| r.environment.id == *e) && self.status.is_none_or(|s| r.status == s) && has(&object, r) && has(&team, r) && says(r)
        }).collect();
        out.sort_by(|a, b| (all[*b].time, &all[*b].id).cmp(&(all[*a].time, &all[*a].id)));
        out
    }
}

/// The name that something has now, or had if it's gone.
pub fn called(m: &Model, n: &Named) -> String {
    m.objects.get(&n.id).filter(|o| o.kind != ObjectKind::Root).map(|o| o.name.clone()).or_else(|| m.environments.get(&n.id).map(|e| e.name.clone())).unwrap_or_else(|| if n.name.is_empty() { n.id.clone() } else { n.name.clone() })
}

/// The environments that releases are of but that aren't there any more, with the names they had.
pub fn gone_environments(m: &Model, all: &[Release]) -> Vec<Named> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    all.iter().map(|r| &r.environment).filter(|e| !m.environments.contains_key(&e.id) && seen.insert(&e.id)).cloned().collect()
}
