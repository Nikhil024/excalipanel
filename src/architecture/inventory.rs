//! Tables of all that's in a model, whether it's on a diagram or not: which rows there are and in what order, what's
//! missing in them, how often things are used, and the commands to change several at once.

use super::{Command, Connection, Error, Graph, Id, Kind, Model, Object, ObjectKind, Record, Status, Step, StepKind, Subtype, Tag, TagGroup, plain_name, would};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// What's looked for in a list of tags and the like.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Want {
    #[default]
    Any,
    /// Only those without any.
    None,
    One(Id),
}

impl Want {
    fn fits(&self, list: &[Id]) -> bool {
        match self {
            Want::Any => true,
            Want::None => list.is_empty(),
            Want::One(id) => list.contains(id),
        }
    }
}

/// What a table is to show. Where there's a yes or no, `None` is for both.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Filter {
    pub text: String,
    /// All of them if there's none. A connection is in the domains of both of its ends.
    pub domain: Option<Id>,
    pub kind: Option<ObjectKind>,
    /// What kind of an app, a store and so on.
    pub subtype: Option<Subtype>,
    pub status: Option<Status>,
    pub external: Option<bool>,
    pub named: Option<bool>,
    pub caption: Option<bool>,
    pub description: Option<bool>,
    /// Whether it's on a diagram.
    pub shown: Option<bool>,
    /// Whether it has a diagram of its own. Only of those that can.
    pub inside: Option<bool>,
    /// Whether a flow tells of it.
    pub told: Option<bool>,
    pub tag: Want,
    pub technology: Want,
    pub team: Want,
    /// What a connection has an end at or in.
    pub within: Option<Id>,
    /// The same for where it starts and where it leads.
    pub from: Option<Id>,
    pub to: Option<Id>,
    pub via: Want,
    /// What kind of a connection it is, by the word for it in files.
    pub relation: Want,
}

impl Filter {
    /// Whether it shows all there is in its domain.
    pub fn is_open(&self) -> bool {
        let domain = self.domain.clone();
        plain_name(&self.text).is_empty() && Filter { text: self.text.clone(), domain, ..Default::default() } == *self
    }

    /// Takes out what's no longer in the model.
    pub fn mend(&mut self, m: &Model) {
        let gone = |w: &Want, there: &dyn Fn(&Id) -> bool| matches!(w, Want::One(id) if !there(id));
        let object = |id: &Id| m.objects.contains_key(id);
        for (w, there) in [
            (&mut self.tag, &(|id: &Id| m.tags.contains_key(id)) as &dyn Fn(&Id) -> bool),
            (&mut self.technology, &|id: &Id| m.technologies.contains_key(id)),
            (&mut self.team, &|id: &Id| m.teams.contains_key(id)),
            (&mut self.via, &object),
        ] {
            if gone(w, there) {
                *w = Want::Any;
            }
        }
        for end in [&mut self.within, &mut self.from, &mut self.to] {
            *end = end.take().filter(object);
        }
    }

    /// Takes everything back but the domain.
    pub fn clear(&mut self) {
        *self = Filter { domain: self.domain.take(), ..Default::default() };
    }
}

/// A filter with what it needs at hand.
pub struct Finder<'a> {
    m: &'a Model,
    g: &'a Graph,
    f: &'a Filter,
    text: String,
    told: HashSet<Id>,
    within: Option<HashSet<Id>>,
    from: Option<HashSet<Id>>,
    to: Option<HashSet<Id>>,
}

fn yes(want: Option<bool>, is: bool) -> bool {
    want.is_none_or(|w| w == is)
}

/// What the steps of a flow are about.
fn told(steps: &[Step], out: &mut HashSet<Id>) {
    for s in steps {
        match &s.kind {
            StepKind::Process { object } => out.extend(object.clone()),
            StepKind::Message { connection, from, to, .. } => out.extend([connection, from, to].into_iter().flatten().cloned()),
            StepKind::Alternate { paths } | StepKind::Parallel { paths } => paths.iter().for_each(|p| told(&p.steps, out)),
            _ => {}
        }
    }
}

/// The flows that tell of an object or a connection.
pub fn told_in(m: &Model, id: &str) -> Vec<Id> {
    let tells = |steps: &[Step]| {
        let mut all = HashSet::new();
        told(steps, &mut all);
        all.contains(id)
    };
    m.flows.values().filter(|f| tells(&f.steps)).map(|f| f.id.clone()).collect()
}

/// The same for all of them at once, for what goes through many.
pub fn all_told(m: &Model) -> HashMap<Id, Vec<Id>> {
    let mut out: HashMap<Id, Vec<Id>> = HashMap::new();
    for f in m.flows.values() {
        let mut all = HashSet::new();
        told(&f.steps, &mut all);
        all.into_iter().for_each(|i| out.entry(i).or_default().push(f.id.clone()));
    }
    out
}

/// Whether a step by itself is about an object or a connection.
pub fn tells_of(s: &Step, id: &str) -> bool {
    match &s.kind {
        StepKind::Process { object } => object.as_deref() == Some(id),
        StepKind::Message { connection, from, to, .. } => [connection, from, to].into_iter().any(|x| x.as_deref() == Some(id)),
        _ => false,
    }
}

/// The flows that a flow leads to, each once.
pub fn led_to(f: &super::Flow) -> Vec<Id> {
    let to = |s: &&Step| if let StepKind::Subflow { flow } = &s.kind { flow.clone() } else { None };
    let mut seen = HashSet::new();
    super::flows::all(&f.steps).iter().filter_map(to).filter(|t| seen.insert(t.clone())).collect()
}

/// The other flows that lead to a flow.
pub fn leading_to(m: &Model, id: &str) -> Vec<Id> {
    m.flows.values().filter(|f| f.id != id && led_to(f).iter().any(|t| t == id)).map(|f| f.id.clone()).collect()
}

/// Whether something would have a diagram of what's in it. A component only if there's code in it, as most have none here.
pub fn has_inside(g: &Graph, o: &Object) -> bool {
    o.kind.level_inside().is_some() && (o.kind != ObjectKind::Component || !g.children(&o.id).is_empty())
}

impl<'a> Finder<'a> {
    pub fn new(m: &'a Model, g: &'a Graph, f: &'a Filter) -> Finder<'a> {
        let mut all = HashSet::new();
        if f.told.is_some() {
            m.flows.values().for_each(|f| told(&f.steps, &mut all));
        }
        let inside = |id: &Option<Id>| id.as_ref().map(|id| g.with_inside(id).into_iter().collect::<HashSet<_>>());
        Finder { m, g, f, text: plain_name(&f.text), told: all, within: inside(&f.within), from: inside(&f.from), to: inside(&f.to) }
    }

    fn says(&self, texts: &[&str]) -> bool {
        self.text.is_empty() || texts.iter().any(|t| plain_name(t).contains(&self.text))
    }

    pub fn object(&self, o: &Object) -> bool {
        let f = self.f;
        // groups only hold things together, and nodes are told about by what's on them, so nothing is missing in them
        let group = o.kind == ObjectKind::Group || o.kind.is_deployed();
        let status = o.kind != ObjectKind::Group;
        let has = |want: Option<bool>, is: bool| yes(want, is) && !(group && want == Some(false));
        let some = |want: &Want, list: &[Id]| want.fits(list) && !(group && *want == Want::None);
        o.kind != ObjectKind::Root
            && f.domain.as_ref().is_none_or(|d| o.domain == *d)
            && f.kind.is_none_or(|k| o.kind == k)
            && f.subtype.is_none_or(|s| self.m.meant(o).subtype == Some(s))
            && f.status.is_none_or(|s| o.status == s && status)
            && f.external.is_none_or(|e| self.m.meant(o).external == e && status)
            && has(f.caption, !o.caption.trim().is_empty())
            && has(f.description, !o.description.trim().is_empty())
            && has(f.shown, !self.g.shown_in(&o.id).is_empty())
            && f.inside.is_none_or(|i| has_inside(self.g, o) && self.g.inside(self.m, &o.id).is_empty() != i)
            && yes(f.told, self.told.contains(&o.id))
            && some(&f.tag, &o.tags)
            && some(&f.technology, &o.technologies)
            && some(&f.team, &o.teams)
            && self.says(&[&o.name, &o.caption])
    }

    pub fn connection(&self, c: &Connection) -> bool {
        let f = self.f;
        let end = |id: &Id| self.m.objects.get(id);
        let name = |id: &Id| end(id).map_or("", |o| o.name.as_str());
        let is = |set: &Option<HashSet<Id>>, id: &Id| set.as_ref().is_none_or(|s| s.contains(id));
        f.domain.as_ref().is_none_or(|d| [&c.from, &c.to].into_iter().any(|e| end(e).is_some_and(|o| o.domain == *d)))
            && f.status.is_none_or(|s| c.status == s)
            && yes(f.named, !c.name.trim().is_empty())
            && yes(f.description, !c.description.trim().is_empty())
            && yes(f.shown, !self.g.drawn_in(&c.id).is_empty())
            && yes(f.told, self.told.contains(&c.id))
            && f.tag.fits(&c.tags)
            && f.technology.fits(&c.technologies)
            && f.via.fits(c.via.as_slice())
            && match &f.relation {
                Want::Any => true,
                Want::None => c.relation.is_none(),
                Want::One(r) => c.relation.is_some_and(|x| x.id() == r),
            }
            && (is(&self.within, &c.from) || is(&self.within, &c.to))
            && is(&self.from, &c.from)
            && is(&self.to, &c.to)
            && self.says(&[&c.name, name(&c.from), name(&c.to), c.via.as_ref().map_or("", name)])
    }
}

/// How many objects or connections fit.
pub fn count(m: &Model, g: &Graph, kind: Kind, f: &Filter) -> usize {
    let find = Finder::new(m, g, f);
    match kind {
        Kind::Object => m.objects.values().filter(|o| find.object(o)).count(),
        _ => m.connections.values().filter(|c| find.connection(c)).count(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Column {
    #[default]
    Name,
    Type,
    Status,
    From,
    To,
    Via,
    /// On how many diagrams.
    Usage,
    /// How long it is.
    Description,
    /// The diagram of a flow, how many steps it has, and when it was changed.
    Place,
    Steps,
    Changed,
    Tags,
    /// How many people worked on it, and how often it was opened and changed in a time.
    People,
    Opened,
    Edits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sort {
    pub by: Column,
    pub down: bool,
}

impl Sort {
    /// What a click on the head of a column makes of it. Numbers start with the largest.
    pub fn clicked(self, by: Column) -> Sort {
        if self.by == by { Sort { down: !self.down, ..self } } else { Sort { by, down: matches!(by, Column::Usage | Column::Description | Column::Steps | Column::Changed | Column::People | Column::Opened | Column::Edits) } }
    }
}

/// Puts rows in order. Those that are the same go by name, whichever way the others go.
fn sorted<T: Ord>(mut all: Vec<Id>, sort: Sort, name: impl Fn(&Id) -> String, key: impl Fn(&Id) -> T) -> Vec<Id> {
    all.sort_by_cached_key(|id| (name(id), id.clone()));
    let mut keyed: Vec<(T, Id)> = all.into_iter().map(|id| (key(&id), id)).collect();
    keyed.sort_by(|a, b| if sort.down { b.0.cmp(&a.0) } else { a.0.cmp(&b.0) });
    keyed.into_iter().map(|k| k.1).collect()
}

/// A row in the table of objects.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// An object, the root of a domain where there are several, or an environment, which is no object.
    pub id: Id,
    pub depth: usize,
    /// Whether all that's in it is shown. Nothing if there isn't anything.
    pub folds: Option<bool>,
    /// The others are only there for where they are.
    pub fits: bool,
}

/// Where each tag is, going by the order that the user gave them and their groups.
fn tag_places(m: &Model) -> HashMap<Id, usize> {
    tags_in_order(m).into_iter().flat_map(|g| g.1).enumerate().map(|(i, t)| (t.id.clone(), i)).collect()
}

/// What sorts by tags: those with the first tag come first, and among them those with the second. Without any it's last, whichever way
/// it goes.
fn tag_key(places: &HashMap<Id, usize>, tags: &[Id], down: bool) -> (usize, Vec<usize>) {
    let mut l: Vec<usize> = tags.iter().filter_map(|t| places.get(t).copied()).collect();
    l.sort_unstable();
    (usize::from(l.is_empty() != down), l)
}

/// The objects as a tree. With a filter it has those that fit, and what they're in. What's in `open` shows all that's
/// in it, whether that fits or not.
pub fn object_rows(m: &Model, g: &Graph, f: &Filter, sort: Sort, open: &HashSet<Id>) -> Vec<Row> {
    let find = Finder::new(m, g, f);
    let all = f.is_open();
    let fits: HashSet<&Id> = if all { HashSet::new() } else { m.objects.values().filter(|o| find.object(o)).map(|o| &o.id).collect() };
    let mut holds: HashSet<&Id> = HashSet::new();
    for id in &fits {
        let mut up = m.objects[*id].parent.as_ref();
        // it ends at an environment, which is noted as well
        while let Some(p) = up.filter(|p| holds.insert(p)) {
            up = m.objects.get(p).and_then(|o| o.parent.as_ref());
        }
    }
    struct Tree<'a, F: Fn(&Id) -> bool, H: Fn(&Id) -> bool> {
        m: &'a Model,
        g: &'a Graph,
        sort: Sort,
        open: &'a HashSet<Id>,
        fits: F,
        holds: H,
        /// Where each tag is among all, if it's sorted by these.
        tags: HashMap<Id, usize>,
        out: Vec<Row>,
    }
    impl<F: Fn(&Id) -> bool, H: Fn(&Id) -> bool> Tree<'_, F, H> {
        fn branch(&mut self, of: &str, depth: usize, every: bool) {
            let inside = self.g.children(of).iter().filter(|c| every || (self.fits)(c) || (self.holds)(c)).cloned().collect();
            let o = |id: &Id| &self.m.objects[id];
            let number = |n: usize| (n, vec![]);
            let key = |id: &Id| number(match self.sort.by {
                Column::Tags => return tag_key(&self.tags, &o(id).tags, self.sort.down),
                Column::Type => o(id).kind as usize * 100 + self.m.meant(o(id)).subtype.map_or(0, |s| s as usize + 1),
                Column::Status => o(id).status as usize,
                Column::Usage => self.g.shown_in(id).len(),
                Column::Description => o(id).description.trim().chars().count(),
                _ => 0,
            });
            let mut inside = sorted(inside, self.sort, |id| plain_name(&o(id).name), key);
            if self.sort.down && !matches!(self.sort.by, Column::Type | Column::Status | Column::Usage | Column::Description | Column::Tags) {
                inside.reverse();
            }
            for id in inside {
                let some = !self.g.children(&id).is_empty();
                let open = self.open.contains(&id);
                self.out.push(Row { fits: (self.fits)(&id), depth, folds: some.then_some(open), id: id.clone() });
                if open || (self.holds)(&id) {
                    self.branch(&id, depth + 1, open);
                }
            }
        }
    }
    let mut t = Tree { m, g, sort, open, fits: |id: &Id| all || fits.contains(id), holds: |id: &Id| holds.contains(id), tags: if sort.by == Column::Tags { tag_places(m) } else { HashMap::new() }, out: vec![] };
    let mut domains: Vec<_> = m.domains.values().filter(|d| f.domain.as_ref().is_none_or(|f| d.id == *f)).collect();
    domains.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.name.cmp(&b.name)));
    let several = domains.len() > 1;
    for d in domains {
        if !several {
            t.branch(&d.root, 0, all);
        } else if all || (t.holds)(&d.root) {
            t.out.push(Row { id: d.root.clone(), depth: 0, folds: None, fits: true });
            t.branch(&d.root, 1, all);
        }
    }
    // where things run comes after what there is
    for e in m.environments_in_order().into_iter().filter(|_| f.domain.is_none()) {
        if all || (t.holds)(&e.id) {
            t.out.push(Row { id: e.id.clone(), depth: 0, folds: None, fits: true });
            t.branch(&e.id, 1, all);
        }
    }
    t.out
}

/// The connections that fit, in order.
pub fn connection_rows(m: &Model, g: &Graph, f: &Filter, sort: Sort) -> Vec<Id> {
    let find = Finder::new(m, g, f);
    let all: Vec<Id> = m.connections.values().filter(|c| find.connection(c)).map(|c| c.id.clone()).collect();
    let c = |id: &Id| &m.connections[id];
    let name = |id: &Id| m.objects.get(id).map(|o| plain_name(&o.name)).unwrap_or_default();
    // those without a name go last
    let own = |id: &Id| (c(id).name.trim().is_empty(), plain_name(&c(id).name), name(&c(id).from), name(&c(id).to));
    let word = |s: String| (0, s, vec![]);
    let number = |n: usize| (n, String::new(), vec![]);
    let places = if sort.by == Column::Tags { tag_places(m) } else { HashMap::new() };
    let key = |id: &Id| match sort.by {
        // those without one go last
        Column::Type => number(c(id).relation.map_or(usize::MAX, |r| r as usize)),
        Column::Name | Column::Place | Column::Steps | Column::Changed | Column::People | Column::Opened | Column::Edits => number(0),
        Column::Tags => {
            let (none, l) = tag_key(&places, &c(id).tags, sort.down);
            (none, String::new(), l)
        }
        Column::From => word(name(&c(id).from)),
        Column::To => word(name(&c(id).to)),
        Column::Via => c(id).via.as_ref().map_or((1, String::new(), vec![]), |v| word(name(v))),
        Column::Status => number(c(id).status as usize),
        Column::Usage => number(g.drawn_in(id).len()),
        Column::Description => number(c(id).description.trim().chars().count()),
    };
    let own = |id: &Id| {
        let o = own(id);
        format!("{}\u{1}{}\u{1}{}\u{1}{}", u8::from(o.0), o.1, o.2, o.3)
    };
    let mut out = sorted(all, sort, own, key);
    if sort.down && sort.by == Column::Name {
        out.reverse();
    }
    out
}

// ------------------------------------------------------------------ gaps

/// Something that's not known about an object or a connection yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    Name,
    Caption,
    Description,
    Technology,
    Team,
    /// It's on no diagram.
    Diagram,
    /// There's no diagram of what's in it.
    Inside,
}

impl Gap {
    pub const OBJECTS: &[Gap] = &[Gap::Caption, Gap::Description, Gap::Technology, Gap::Team, Gap::Diagram, Gap::Inside];
    pub const CONNECTIONS: &[Gap] = &[Gap::Name, Gap::Description, Gap::Technology, Gap::Diagram];

    pub fn is_in(self, f: &Filter) -> bool {
        match self {
            Gap::Name => f.named == Some(false),
            Gap::Caption => f.caption == Some(false),
            Gap::Description => f.description == Some(false),
            Gap::Technology => f.technology == Want::None,
            Gap::Team => f.team == Want::None,
            Gap::Diagram => f.shown == Some(false),
            Gap::Inside => f.inside == Some(false),
        }
    }

    /// Has a filter only show those with this gap, besides what else it asks for, or no longer.
    pub fn set(self, f: &mut Filter, on: bool) {
        let (no, none) = if on { (Some(false), Want::None) } else { (None, Want::Any) };
        match self {
            Gap::Name => f.named = no,
            Gap::Caption => f.caption = no,
            Gap::Description => f.description = no,
            Gap::Technology => f.technology = none,
            Gap::Team => f.team = none,
            Gap::Diagram => f.shown = no,
            Gap::Inside => f.inside = no,
        }
    }
}

/// How many objects or connections of a domain, or of all, have each gap. They're as many as the filter with it finds.
pub fn gaps(m: &Model, g: &Graph, kind: Kind, domain: Option<&Id>) -> Vec<(Gap, usize)> {
    let list = if kind == Kind::Object { Gap::OBJECTS } else { Gap::CONNECTIONS };
    let with = |gap: &Gap| {
        let mut f = Filter { domain: domain.cloned(), ..Default::default() };
        gap.set(&mut f, true);
        count(m, g, kind, &f)
    };
    list.iter().map(|gap| (*gap, with(gap))).collect()
}

// ------------------------------------------------------------------ usage

/// How many different objects and connections have something, however many diagrams they're on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Uses {
    pub objects: usize,
    pub connections: usize,
}

impl Uses {
    pub fn all(self) -> usize {
        self.objects + self.connections
    }
}

/// The uses of all tags, technologies and teams, in a domain or everywhere. Those without any aren't there.
pub fn uses(m: &Model, domain: Option<&Id>) -> HashMap<Id, Uses> {
    let mut out: HashMap<Id, Uses> = HashMap::new();
    let here = |id: &Id| domain.is_none_or(|d| m.objects.get(id).is_some_and(|o| o.domain == *d));
    let once = |lists: &[&[Id]]| lists.iter().flat_map(|l| l.iter()).cloned().collect::<HashSet<Id>>();
    for o in m.objects.values().filter(|o| here(&o.id)) {
        for id in once(&[&o.tags, &o.technologies, &o.teams]) {
            out.entry(id).or_default().objects += 1;
        }
    }
    for c in m.connections.values().filter(|c| here(&c.from) || here(&c.to)) {
        for id in once(&[&c.tags, &c.technologies]) {
            out.entry(id).or_default().connections += 1;
        }
    }
    out
}

/// The technologies of the model, the most used first.
pub fn technologies_by_use(m: &Model, domain: Option<&Id>) -> Vec<(Id, Uses)> {
    ranked(m, &uses(m, domain))
}

/// The same with uses that were counted already.
pub fn ranked(m: &Model, uses: &HashMap<Id, Uses>) -> Vec<(Id, Uses)> {
    let mut all: Vec<(Id, Uses)> = m.technologies.keys().map(|t| (t.clone(), uses.get(t).copied().unwrap_or_default())).collect();
    all.sort_by_cached_key(|(id, u)| (std::cmp::Reverse(u.all()), plain_name(&m.technologies[id].name), id.clone()));
    all
}

/// The groups of tags with their tags, each in the order the user gave them.
pub fn tags_in_order(m: &Model) -> Vec<(Arc<TagGroup>, Vec<Arc<Tag>>)> {
    let mut groups: Vec<_> = m.tag_groups.values().cloned().collect();
    groups.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
    let mut inside: HashMap<&Id, Vec<Arc<Tag>>> = HashMap::new();
    m.tags.values().for_each(|t| inside.entry(&t.group).or_default().push(t.clone()));
    let mut of = |g: &Id| {
        let mut l = inside.remove(g).unwrap_or_default();
        l.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        l
    };
    groups.into_iter().map(|g| (g.clone(), of(&g.id))).collect()
}

// --------------------------------------------------------------- commands

fn patch(kind: Kind, id: &Id, fields: Value) -> Command {
    Command::Patch { kind, id: id.clone(), fields: fields.as_object().cloned().unwrap_or_default() }
}

/// The lists of ids that objects and connections have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum List {
    Tags,
    Technologies,
    Teams,
}

impl List {
    fn field(self) -> &'static str {
        match self {
            List::Tags => "tags",
            List::Technologies => "technologies",
            List::Teams => "teams",
        }
    }

    /// Nothing if it can't have any, such as a connection teams.
    pub fn of(self, m: &Model, kind: Kind, id: &str) -> Option<Vec<Id>> {
        match kind {
            Kind::Object => {
                let o = m.objects.get(id)?;
                match self {
                    List::Tags => Some(o.tags.clone()),
                    List::Technologies => (o.kind != ObjectKind::Group).then(|| o.technologies.clone()),
                    List::Teams => Some(o.teams.clone()),
                }
            }
            Kind::Connection => {
                let c = m.connections.get(id)?;
                match self {
                    List::Tags => Some(c.tags.clone()),
                    List::Technologies => Some(c.technologies.clone()),
                    List::Teams => None,
                }
            }
            _ => None,
        }
    }
}

/// What several have in one of their lists, and how many of them have it. Those that all have come first.
pub fn shared(m: &Model, kind: Kind, ids: &[Id], list: List) -> Vec<(Id, usize)> {
    let mut out: Vec<(Id, usize)> = vec![];
    for id in ids {
        let mut seen = HashSet::new();
        for t in list.of(m, kind, id).unwrap_or_default().into_iter().filter(|t| seen.insert(t.clone())) {
            match out.iter_mut().find(|o| o.0 == t) {
                Some(o) => o.1 += 1,
                None => out.push((t, 1)),
            }
        }
    }
    out.sort_by_key(|o| std::cmp::Reverse(o.1));
    out
}

/// Gives something to all of these, or takes it from them. Those for which nothing changes are left alone.
pub fn assign(m: &Model, kind: Kind, ids: &[Id], list: List, what: &str, on: bool) -> Vec<Command> {
    let mut out = vec![];
    for id in ids {
        let Some(mut l) = list.of(m, kind, id).filter(|l| l.iter().any(|t| t == what) != on) else { continue };
        l.retain(|t| t != what);
        if on {
            l.push(what.into());
        }
        let mut f = Map::from_iter([(list.field().to_string(), json!(l))]);
        // else it would have this icon again as soon as it gets the technology back
        if !on && list == List::Technologies && m.objects.get(id).is_some_and(|o| o.icon.as_deref() == Some(what)) {
            f.insert("icon".into(), Value::Null);
        }
        out.push(patch(kind, id, Value::Object(f)));
    }
    out
}

pub fn set_status(m: &Model, objects: &[Id], connections: &[Id], status: Status) -> Vec<Command> {
    let f = json!({ "status": status });
    let own = |o: &&Id| m.objects.get(*o).is_some_and(|o| o.kind != ObjectKind::Group);
    objects.iter().filter(own).map(|o| patch(Kind::Object, o, f.clone())).chain(connections.iter().map(|c| patch(Kind::Connection, c, f.clone()))).collect()
}

/// Has all that use one technology use another.
pub fn replace_technology(m: &Model, old: &str, new: &str) -> Vec<Command> {
    let swapped = |l: &[Id]| {
        let mut seen = HashSet::new();
        l.iter().map(|t| if t == old { new.to_string() } else { t.clone() }).filter(|t| seen.insert(t.clone())).collect::<Vec<Id>>()
    };
    let has = |l: &[Id]| l.iter().any(|t| t == old);
    let mut out = vec![];
    for o in m.objects.values().filter(|o| has(&o.technologies)) {
        let mut f = json!({ "technologies": swapped(&o.technologies) });
        if o.icon.as_deref() == Some(old) {
            f["icon"] = json!(new);
        }
        out.push(patch(Kind::Object, &o.id, f));
    }
    out.extend(m.connections.values().filter(|c| has(&c.technologies)).map(|c| patch(Kind::Connection, &c.id, json!({ "technologies": swapped(&c.technologies) }))));
    out
}

/// Moves one of a list up or down by some places. Only has those whose `order` is another one then.
pub fn reorder(kind: Kind, all: &[(Id, f64)], id: &str, by: isize) -> Vec<Command> {
    let Some(at) = all.iter().position(|a| a.0 == id) else { return vec![] };
    let to = at.saturating_add_signed(by).min(all.len() - 1);
    if to == at {
        return vec![];
    }
    let mut l: Vec<&(Id, f64)> = all.iter().collect();
    let one = l.remove(at);
    l.insert(to, one);
    l.iter().enumerate().filter(|(i, a)| a.1 != *i as f64).map(|(i, a)| patch(kind, &a.0, json!({ "order": i as f64 }))).collect()
}

/// Leaves out what goes with another one of them anyway.
fn tops(m: &Model, ids: &[Id]) -> Vec<Id> {
    let all: HashSet<&Id> = ids.iter().collect();
    ids.iter().filter(|id| !m.above(id).iter().any(|a| all.contains(&a.id))).cloned().collect()
}

/// Deletes all of these from the model.
pub fn delete_all(m: &Model, kind: Kind, ids: &[Id]) -> Vec<Command> {
    let ids = if kind == Kind::Object { tops(m, ids) } else { ids.to_vec() };
    ids.into_iter().map(|id| Command::Delete { kind, id }).collect()
}

/// Takes all of these off every diagram. They stay in the model.
pub fn take_off(m: &Model, kind: Kind, ids: &[Id]) -> Vec<Command> {
    let mut out = vec![];
    for d in m.diagrams.values() {
        match kind {
            Kind::Object => out.extend(
                d.placements.values().filter(|p| ids.contains(&p.object)).map(|p| Command::Unplace { diagram: d.id.clone(), placement: p.id.clone() }),
            ),
            Kind::Connection => {
                out.extend(d.edges.values().filter(|e| ids.contains(&e.connection)).map(|e| Command::Hide { diagram: d.id.clone(), edge: e.id.clone() }));
            }
            _ => {}
        }
    }
    out
}

/// Copies objects with all that's in them, and the connections among what's copied. They get names of their own, and
/// are on no diagram. Gives the commands and the ids of the copies.
pub fn duplicate(m: &Model, g: &Graph, ids: &[Id], new_id: &mut dyn FnMut() -> Id) -> Result<(Vec<Command>, Vec<Id>), Error> {
    let mut commands: Vec<Command> = vec![];
    let mut copies = vec![];
    for top in tops(m, ids) {
        let Some(o) = m.objects.get(&top).filter(|o| o.kind != ObjectKind::Root) else { continue };
        let inside = g.with_inside(&top);
        let new: HashMap<&Id, Id> = inside.iter().map(|id| (id, new_id())).collect();
        let mut n = 1;
        loop {
            let name = if n == 1 { format!("{} copy", o.name) } else { format!("{} copy {n}", o.name) };
            let mut more = vec![];
            for id in &inside {
                let mut c = Object::clone(&m.objects[id]);
                c.id = new[id].clone();
                if *id == top {
                    c.name = name.clone();
                } else {
                    c.parent = c.parent.map(|p| new.get(&p).cloned().unwrap_or(p));
                }
                (c.created, c.updated, c.external_id, c.handles, c.labels, c.places) = (0, 0, None, vec![], Default::default(), vec![]);
                more.push(Command::Put { record: Record::Object(Arc::new(c)) });
            }
            for c in m.connections.values().filter(|c| new.contains_key(&c.from) && new.contains_key(&c.to)) {
                let mut k = Connection::clone(c);
                (k.id, k.from, k.to) = (new_id(), new[&c.from].clone(), new[&c.to].clone());
                k.via = k.via.map(|v| new.get(&v).cloned().unwrap_or(v));
                (k.created, k.updated, k.external_id, k.handles, k.labels) = (0, 0, None, vec![], Default::default());
                more.push(Command::Put { record: Record::Connection(Arc::new(k)) });
            }
            let all: Vec<Command> = commands.iter().cloned().chain(more).collect();
            match would(m, &all, 0) {
                Ok(_) => {
                    commands = all;
                    copies.push(new[&top].clone());
                    break;
                }
                // that name is there already, next to it or inside
                Err(e) if n < 1000 && matches!(e.code, super::Code::DuplicateName | super::Code::EnclosingName) => n += 1,
                Err(e) => return Err(e),
            }
        }
    }
    Ok((commands, copies))
}
