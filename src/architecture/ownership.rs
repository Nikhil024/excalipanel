//! Who owns what, how much of it has an owner at all, and what lies between the teams.
//!
//! Counted are systems, apps, stores and components of one's own that are still there. People, groups, code and where things run aren't,
//! nor is what others run or what's only in something of theirs.

use super::{Diagram, Id, Model, Object, ObjectKind, Status, Team, plain_name};
use crate::geom::Pt;
use crate::model::Element;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// The three levels that are told apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    Systems,
    /// Apps and stores.
    Apps,
    Components,
}

impl Tier {
    pub const ALL: [Tier; 3] = [Tier::Systems, Tier::Apps, Tier::Components];

    pub fn of(k: ObjectKind) -> Option<Tier> {
        match k {
            ObjectKind::System => Some(Tier::Systems),
            ObjectKind::App | ObjectKind::Store => Some(Tier::Apps),
            ObjectKind::Component => Some(Tier::Components),
            _ => None,
        }
    }
}

/// Of how many it's known who owns them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Share {
    /// With an owner of their own.
    pub own: usize,
    /// Without one, but in something that has one.
    pub within: usize,
    pub all: usize,
}

impl Share {
    fn percent(n: usize, all: usize) -> usize {
        // what isn't whole is never called so
        if all == 0 { 100 } else { n * 100 / all }
    }

    /// How many of a hundred have an owner of their own, or with `inside` also those that are in something owned.
    pub fn of_hundred(&self, inside: bool) -> usize {
        Share::percent(self.own + if inside { self.within } else { 0 }, self.all)
    }
}

/// What a team owns. The one without a team has what nobody does.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Owned {
    pub team: Option<Id>,
    pub name: String,
    pub color: String,
    /// With an owner of their own, by their level and name. For the one without a team, those that nobody owns in any way.
    pub own: Vec<Id>,
    /// Those that are only in something that it owns.
    pub within: Vec<Id>,
    /// Where it is on the map, and how large. One is as large as what owns most would be alone.
    pub at: Pt,
    pub radius: f64,
}

impl Owned {
    pub fn count(&self, inside: bool) -> usize {
        self.own.len() + if inside { self.within.len() } else { 0 }
    }
}

/// The connections between what two own. The numbers are those in `Map::teams`, the lower one first.
#[derive(Clone, Debug, PartialEq)]
pub struct Between {
    pub ends: [usize; 2],
    pub connections: Vec<Id>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Map {
    /// Those that own most first, and what nobody owns last, if there's any.
    pub teams: Vec<Owned>,
    pub between: Vec<Between>,
    pub shares: BTreeMap<Tier, Share>,
}

impl Map {
    /// All levels together.
    pub fn share(&self) -> Share {
        self.shares.values().fold(Share::default(), |a, b| Share { own: a.own + b.own, within: a.within + b.within, all: a.all + b.all })
    }
}

/// Whether it's looked at who owns something. It's no concern if others run it or what it's in, or if it's gone.
pub fn is_counted(m: &Model, o: &Object) -> bool {
    let mut up = Some(o);
    for _ in 0..100 {
        match up {
            Some(o) if o.external || o.status == Status::Removed => return false,
            Some(o) => up = o.parent.as_ref().and_then(|p| m.objects.get(p)).map(|p| &**p),
            None => break,
        }
    }
    Tier::of(o.kind).is_some()
}

/// The teams of an object, or else of the nearest that it's in and that has some. Tells whether they're its own.
pub fn owners<'a>(m: &'a Model, o: &'a Object) -> (Vec<&'a Id>, bool) {
    let mut up = Some(o);
    for i in 0..100 {
        let Some(now) = up else { break };
        let l: Vec<&Id> = now.teams.iter().filter(|t| m.teams.contains_key(*t)).collect();
        if !l.is_empty() {
            return (l, i == 0);
        }
        up = now.parent.as_ref().and_then(|p| m.objects.get(p)).map(|p| &**p);
    }
    (vec![], false)
}

/// Who owns what in a domain or everywhere. With `inside`, the circles are as large as with all that's in what's owned.
pub fn map(m: &Model, domain: Option<&Id>, inside: bool) -> Map {
    let mut out = Map::default();
    let mut teams: BTreeMap<Option<&Id>, Owned> = BTreeMap::new();
    for t in m.teams.values() {
        teams.insert(Some(&t.id), Owned { team: Some(t.id.clone()), name: t.name.clone(), color: color_of(t), ..Default::default() });
    }
    out.shares = Tier::ALL.into_iter().map(|t| (t, Share::default())).collect();
    let mut counted: Vec<&Arc<Object>> = m.objects.values().filter(|o| domain.is_none_or(|d| o.domain == *d) && is_counted(m, o)).collect();
    counted.sort_by_cached_key(|o| (Tier::of(o.kind), plain_name(&m.path_of(&o.id)), o.id.clone()));
    for o in counted {
        let share = out.shares.entry(Tier::of(o.kind).expect("only those are counted")).or_default();
        share.all += 1;
        match owners(m, o) {
            (l, _) if l.is_empty() => teams.entry(None).or_default().own.push(o.id.clone()),
            (l, own) => {
                *(if own { &mut share.own } else { &mut share.within }) += 1;
                for t in l {
                    let t = teams.entry(Some(t)).or_default();
                    if own { &mut t.own } else { &mut t.within }.push(o.id.clone());
                }
            }
        }
    }
    // one that's only in another domain says nothing here
    let mut all: Vec<Owned> = teams.into_values().filter(|t| domain.is_none() || t.count(true) > 0).collect();
    all.sort_by_cached_key(|t| (t.team.is_none(), std::cmp::Reverse(t.count(inside)), plain_name(&t.name), t.team.clone()));
    let number: HashMap<Option<&Id>, usize> = all.iter().enumerate().map(|(i, t)| (t.team.as_ref(), i)).collect();
    let mut between: BTreeMap<[usize; 2], Vec<Id>> = BTreeMap::new();
    for c in m.connections.values().filter(|c| c.status != Status::Removed) {
        // what somebody owns counts whatever it is, and what nobody does if somebody should
        let sides = [&c.from, &c.to].map(|e| m.objects.get(e).map(|o| m.meant(o)).map(|o| (owners(m, o).0, is_counted(m, o))));
        let [Some((a, a_counts)), Some((b, b_counts))] = sides else { continue };
        if a.is_empty() && !a_counts || b.is_empty() && !b_counts || a.is_empty() && b.is_empty() || a.iter().any(|t| b.contains(t)) {
            continue;
        }
        let there = |l: Vec<&Id>| -> Vec<usize> { if l.is_empty() { number.get(&None).copied().into_iter().collect() } else { l.into_iter().filter_map(|t| number.get(&Some(t)).copied()).collect() } };
        let (a, b) = (there(a), there(b));
        for i in &a {
            for j in b.iter().filter(|j| *j != i) {
                between.entry([*i.min(j), *i.max(j)]).or_default().push(c.id.clone());
            }
        }
    }
    out.between = between.into_iter().map(|(ends, connections)| Between { ends, connections }).collect();
    let most = all.iter().map(|t| t.count(inside)).max().unwrap_or(0).max(1) as f64;
    for t in &mut all {
        // the ground grows with what's owned, and not the width. A team without anything is there too
        t.radius = (t.count(inside) as f64 / most).sqrt().max(0.34);
    }
    lay_out(&mut all, &out.between);
    out.teams = all;
    out
}

/// How far apart circles are at least, as a part of the radius of the largest.
const APART: f64 = 0.55;

/// Puts the circles so that those with much between them are close and none are on each other. The same ones always get the same places.
fn lay_out(all: &mut [Owned], between: &[Between]) {
    let n = all.len();
    if n < 2 {
        return;
    }
    // they start on a ring, those with the most in it first
    let around = std::f64::consts::TAU / n as f64;
    let far = (n as f64 * (1.0 + APART) / std::f64::consts::PI).max(1.4);
    for (i, t) in all.iter_mut().enumerate() {
        let a = around * i as f64 - std::f64::consts::FRAC_PI_2;
        t.at = [far * a.cos() * 1.5, far * a.sin()];
    }
    let most = between.iter().map(|b| b.connections.len()).max().unwrap_or(1) as f64;
    for round in 0..260 {
        let strength = 0.09 * (1.0 - round as f64 / 260.0) + 0.01;
        let mut by = vec![[0.0f64; 2]; n];
        for b in between {
            let [i, j] = b.ends;
            let d = [all[j].at[0] - all[i].at[0], all[j].at[1] - all[i].at[1]];
            let k = strength * (0.35 + 0.65 * b.connections.len() as f64 / most);
            let long = d[0].hypot(d[1]).max(1e-6);
            let wanted = all[i].radius + all[j].radius + APART;
            let pull = k * (long - wanted).max(0.0) / long;
            for x in 0..2 {
                by[i][x] += d[x] * pull;
                by[j][x] -= d[x] * pull;
            }
        }
        for (t, b) in all.iter_mut().zip(&by) {
            // and all of them a little to the middle, as wide as a window is
            t.at = [t.at[0] * (1.0 - strength * 0.10) + b[0], t.at[1] * (1.0 - strength * 0.22) + b[1]];
        }
        push_apart(all, 1);
    }
    push_apart(all, 4000);
}

fn push_apart(all: &mut [Owned], rounds: usize) {
    for _ in 0..rounds {
        let mut fine = true;
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                let d = [all[j].at[0] - all[i].at[0], all[j].at[1] - all[i].at[1]];
                let long = d[0].hypot(d[1]);
                let wanted = all[i].radius + all[j].radius + APART;
                if long >= wanted - 1e-6 {
                    continue;
                }
                fine = false;
                // two in the very same place go apart in some way that's always the same
                let way = if long > 1e-6 { [d[0] / long, d[1] / long] } else { let a = (i * 7 + j) as f64; [a.cos(), a.sin()] };
                let by = (wanted - long) / 2.0 + 1e-6;
                for (k, w) in way.iter().enumerate() {
                    all[i].at[k] -= w * by;
                    all[j].at[k] += w * by;
                }
            }
        }
        if fine {
            return;
        }
    }
}

/// The colours that teams without one get, always the same for each.
const COLORS: [&str; 6] = ["#1971c2", "#2f9e44", "#c2255c", "#6741d9", "#0c8599", "#846358"];

pub fn color_of(t: &Team) -> String {
    if !t.color.is_empty() {
        return t.color.clone();
    }
    let n = t.id.bytes().fold(0usize, |n, b| n.wrapping_mul(31).wrapping_add(b as usize));
    COLORS[n % COLORS.len()].into()
}

/// A light tone of a colour, as the ground of something.
fn light(color: &str) -> String {
    let c = crate::color::resolve(color, false);
    let part = |x: u8| (f64::from(x) * 0.30 + 255.0 * 0.70).round() as u8;
    format!("#{:02x}{:02x}{:02x}", part(c.0), part(c.1), part(c.2))
}

/// Line and ground of what nobody owns, or nobody has to.
const NOBODYS: [&str; 2] = ["#868e96", "#f1f3f5"];

/// Has everything on a diagram be in the colour of who owns it. With two owners the ground is that of the first and the line that of the
/// second. `of` says which placement an element is of.
pub(super) fn paint(m: &Model, d: &Diagram, all: &mut [Arc<Element>], of: &dyn Fn(&Element) -> Option<Id>) {
    let mut was: HashMap<Id, (String, [String; 2])> = HashMap::new();
    for e in all.iter().filter(|e| e.kind == crate::model::Kind::Rectangle) {
        let Some(o) = d.placements.get(&e.id).and_then(|p| m.objects.get(&p.object)).filter(|o| o.kind != ObjectKind::Group) else { continue };
        let l: Vec<String> = owners(m, m.meant(o)).0.into_iter().filter_map(|t| m.teams.get(t)).map(|t| color_of(t)).collect();
        let new = match &l[..] {
            [] => NOBODYS.map(String::from),
            [one, more @ ..] => [more.first().unwrap_or(one).clone(), light(one)],
        };
        was.insert(e.id.clone(), (e.stroke_color.clone(), new));
    }
    for e in all.iter_mut() {
        let Some((line, new)) = of(e).and_then(|p| was.get(&p)) else { continue };
        let whole = d.placements.contains_key(&e.id);
        if !whole && (e.stroke_color != *line || !matches!(e.kind, crate::model::Kind::Line | crate::model::Kind::Ellipse)) {
            continue;
        }
        let e = Arc::make_mut(e);
        e.stroke_color = new[0].clone();
        if whole && e.background_color != "transparent" {
            e.background_color = new[1].clone();
        }
    }
}

/// All teams that a connection is between, for telling whom to ask.
pub fn teams_of(m: &Model, connection: &str) -> BTreeSet<Id> {
    let Some(c) = m.connections.get(connection) else { return BTreeSet::new() };
    [&c.from, &c.to].into_iter().filter_map(|e| m.objects.get(e)).flat_map(|o| owners(m, m.meant(o)).0).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circles_are_apart() {
        for n in [2, 3, 5, 12, 40] {
            let mut all: Vec<Owned> = (0..n).map(|i| Owned { radius: 0.34 + 0.66 * ((i * 37) % 11) as f64 / 11.0, ..Default::default() }).collect();
            let between: Vec<Between> = (0..n).flat_map(|i| (i + 1..n).filter(move |j| (i * j) % 3 == 0).map(move |j| Between { ends: [i, j], connections: vec!["c".into(); 1 + i % 4] })).collect();
            lay_out(&mut all, &between);
            let mut again = all.clone();
            again.iter_mut().for_each(|t| t.at = [0.0; 2]);
            lay_out(&mut again, &between);
            assert_eq!(all, again);
            for i in 0..n {
                for j in i + 1..n {
                    let d = (all[i].at[0] - all[j].at[0]).hypot(all[i].at[1] - all[j].at[1]);
                    assert!(d > all[i].radius + all[j].radius + APART * 0.7, "{n}: {i} and {j} are {d} apart");
                }
            }
        }
    }
}
