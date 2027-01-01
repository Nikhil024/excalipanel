//! The rest of what's in the files: diagrams, flows, decisions and rules, which refer to all else. And what's no longer in them.

use super::*;
use crate::architecture::merge_patch;

type Shown = (Id, Option<[f64; 4]>, bool);

impl<'a> Reader<'a, '_> {
    pub(super) fn all(&mut self, docs: &[Node<'a>], gone: Gone) {
        for (i, n) in docs.iter().enumerate() {
            self.only(n, TOP);
            let v = n.get(KEY).and_then(|v| v.text());
            match v.as_deref().map(|v| v.trim().parse::<u64>()) {
                Some(Ok(VERSION)) => {}
                None if i > 0 => {}
                Some(Ok(v)) if v > VERSION => self.wrong(&n.get(KEY).unwrap_or(n.clone()), format!("Version {v} is newer than what this app reads ({VERSION}).")),
                _ => self.wrong(&n.get(KEY).unwrap_or(n.clone()), format!("It has to begin with `{KEY}: {VERSION}`.")),
            }
        }
        if !self.out.issues.is_empty() {
            return;
        }
        let mut items: Vec<Item> = vec![];
        for n in docs {
            if let Some(x) = n.get("domains") {
                for (id, x) in self.domain_list(&x) {
                    self.sections(&x, Up::Domain(id), &[ObjectKind::Group, ObjectKind::Actor, ObjectKind::System], &mut items);
                }
            }
        }
        // what a file says about all that's in it
        let mut own: Vec<Option<Id>> = vec![];
        let mut named = false;
        for n in docs {
            let said = self.text(n, "domain").map(|d| clean(&d)).filter(|d| !d.is_empty());
            own.push(said.map(|d| match self.domains.get(&plain_name(&d)) {
                Some(id) => id.clone(),
                None => {
                    // the only one there is, of a model that has nothing in it yet, gets the name
                    let empty = self.m.domains.values().next().filter(|x| !named && self.m.domains.len() == 1 && self.roots.len() == 1 && self.m.objects.len() == 1 && !self.from.contains_key(&x.id)).cloned();
                    let at = n.get("domain").unwrap_or(n.clone());
                    match empty {
                        Some(x) => {
                            named = true;
                            self.domains.clear();
                            self.domains.insert(plain_name(&d), x.id.clone());
                            self.domain_names.insert(x.id.clone(), d.clone());
                            self.patch(Kind::Domain, &x.id, Map::from_iter([("name".to_string(), json!(d))]));
                            self.row(&at, Kind::Domain, &d, Action::Update);
                            x.id.clone()
                        }
                        None => {
                            let id = self.new_domain(&d, String::new(), vec![]);
                            self.row(&at, Kind::Domain, &d, Action::New);
                            id
                        }
                    }
                }
            }));
        }
        let usual = match &self.roots.keys().collect::<Vec<_>>()[..] {
            [one] => Some((*one).clone()),
            _ if !self.listed.contains(&Kind::Domain) => self.m.landscape.default_domain.clone().or_else(|| self.m.domains.keys().next().cloned()),
            _ => None,
        };
        self.landscape(docs);
        let first = docs.iter().filter_map(|n| n.get("domains")).find_map(|n| self.things(&n).first().map(|t| t.0.clone())).and_then(|n| self.domains.get(&plain_name(&n)).cloned());
        let mut groups: HashMap<String, Id> = self.m.tag_groups.values().map(|g| (plain_name(&g.name), g.id.clone())).collect();
        let mut tags: Vec<(Id, Vec<String>)> = self.m.tags.values().map(|t| (t.id.clone(), vec![self.m.name_of(Kind::TagGroup, &t.group), t.name.clone()])).collect();
        let mut code: Map<String, Value> = Map::new();
        for n in docs {
            if let Some(x) = n.get("teams") { self.teams(&x) }
            if let Some(x) = n.get("tags") { self.tags(&x, &mut groups, &mut tags) }
            if let Some(x) = n.get("technologies") { self.technology_list(&x) }
            if let Some(x) = n.get("repositories") { self.repository_list(&x, &mut code) }
        }
        tags.into_iter().for_each(|(id, p)| self.tags.add(&id, p));
        if !code.is_empty() {
            self.commands.push(Command::Patch { kind: Kind::Landscape, id: self.m.landscape.id.clone(), fields: Map::from_iter([("code".to_string(), json!({ "repositories": code }))]) });
        }
        for (n, own) in docs.iter().zip(&own) {
            let top = [ObjectKind::Group, ObjectKind::Actor, ObjectKind::System];
            match own.as_ref().or(usual.as_ref()) {
                Some(d) => self.sections(n, Up::Domain(d.clone()), &top, &mut items),
                None => {
                    // each has to say it by itself then
                    let before = items.len();
                    self.sections(n, Up::Waits(n.clone()), &top, &mut items);
                    for i in items.split_off(before) {
                        if i.n.get("in").is_some() { items.push(i) } else { self.wrong(&i.n, format!("There are several domains. Say which one “{}” is `in`, or write `domain:` at the top of the file.", i.name)) }
                    }
                }
            }
            for (kind, word) in INSIDE.iter().take(4) {
                let Some(x) = n.get(word) else { continue };
                for (name, i) in self.things(&x) {
                    match i.get("in") {
                        Some(at) => items.push(Item { kind: *kind, name, n: i, up: Up::Waits(at) }),
                        None => self.wrong(&i, format!("It has to say what “{name}” is `in`, as it stands by itself.")),
                    }
                }
            }
            if let Some(x) = n.get("environments") {
                self.environment_list(&x, &mut items);
            }
        }
        self.place(items);
        self.describe();
        let Some(after) = self.tried() else { return };
        self.connections(docs, &AllNames::new(&after));
        let Some(mut after) = self.tried() else { return };
        let mut names = AllNames::new(&after);
        for n in docs {
            if let Some(x) = n.get("diagrams") {
                self.diagrams(&x, &after, &names, gone);
            }
        }
        if docs.iter().any(|n| n.get("diagrams").is_some()) {
            let Some(a) = self.tried() else { return };
            after = a;
            names = AllNames::new(&after);
        }
        for n in docs {
            if let Some(x) = n.get("flows") { self.flows(&x, &after, &names) }
        }
        let flows = docs.iter().any(|n| n.get("flows").is_some());
        if flows {
            let Some(a) = self.tried() else { return };
            after = a;
            names = AllNames::new(&after);
            self.subflows(docs, &after, &names);
        }
        for n in docs {
            if let Some(x) = n.get("decisions") { self.decisions(&x, &names) }
        }
        self.decided_before(docs);
        let mut rules: Map<String, Value> = Map::new();
        for n in docs {
            if let Some(x) = n.get("rules") { self.rules(&x, &names, &groups, &mut rules) }
        }
        let whole = |k: &str| docs.iter().any(|n| n.get(k).is_some());
        if gone != Gone::Keep {
            let mut more = rules.clone();
            if whole("rules") {
                self.m.landscape.rules.iter().filter(|(id, r)| !self.from.contains_key(*id) && r.what().is_some() && !r.is_adrift(self.m)).for_each(|(id, _)| drop(more.insert(id.clone(), Value::Null)));
            }
            rules = more;
        }
        if !rules.is_empty() {
            self.commands.push(Command::Patch { kind: Kind::Landscape, id: self.m.landscape.id.clone(), fields: Map::from_iter([("rules".to_string(), Value::Object(rules))]) });
        }
        if gone != Gone::Keep && self.out.issues.is_empty() {
            self.take_out(gone, whole("repositories"), whole("rules"), first.filter(|_| !docs.iter().any(|n| n.get("first").is_some())));
        }
        if !self.out.issues.is_empty() {
            return;
        }
        let p = plan(self.m, std::mem::take(&mut self.commands), self.time);
        for e in p.blocked {
            self.blocked(e);
        }
        (self.commands, self.out.effects) = (p.commands, p.effects);
    }

    fn blocked(&mut self, e: crate::architecture::Error) {
        let n = self.from.get(&e.id).cloned();
        let mut i = n.map_or_else(Issue::default, |n| n.issue(String::new()));
        i.message = e.message;
        self.out.issues.push(i);
    }

    /// The model as it is with all that was read so far. Nothing if something is wrong with it.
    fn tried(&mut self) -> Option<Model> {
        if !self.out.issues.is_empty() {
            return None;
        }
        match tried(self.m, &self.commands, self.time) {
            Ok(a) => Some(a),
            Err(e) => {
                self.blocked(e);
                None
            }
        }
    }

    // -------------------------------------------------------------------------- diagrams

    fn diagrams(&mut self, n: &Node<'a>, after: &Model, names: &AllNames, gone: Gone) {
        self.listed.insert(Kind::Diagram);
        let mut groups: HashMap<(Id, String), Id> = after.diagram_groups.values().map(|g| ((g.scope.clone(), plain_name(&g.name)), g.id.clone())).collect();
        let mut last: HashMap<Id, f64> = HashMap::new();
        after.diagrams.values().for_each(|d| { let e = last.entry(d.scope.clone()).or_insert(0.0); *e = e.max(d.order + 1.0) });
        for (name, x) in self.things(n) {
            self.only(&x, &["id", "name", "level", "of", "domain", "environment", "group", "description", "shows", "lines"]);
            let level = self.word::<Level>(&x, "level", "landscape, context, app, component, code or deployment").and_then(|v| serde_json::from_value::<Level>(v).ok());
            let of = match self.text(&x, "of").filter(|s| !s.is_empty()) {
                Some(s) => {
                    let at = x.get("of").unwrap_or(x.clone());
                    let Some(id) = self.refer(&at, &s, names.object(&s, None)) else { continue };
                    Some(id)
                }
                None => None,
            };
            let domain = match self.text(&x, "domain").filter(|s| !s.is_empty()) {
                Some(s) => {
                    let at = x.get("domain").unwrap_or(x.clone());
                    let Some(id) = self.plain(&at, &s, "domain", |r| &r.domains) else { continue };
                    Some(id)
                }
                None => None,
            };
            let level = level.or_else(|| of.as_ref().and_then(|o| after.usual_level(o))).unwrap_or_default();
            let scope = match (level, &of) {
                (Level::Landscape, _) => after.landscape.id.clone(),
                (_, Some(o)) => o.clone(),
                (Level::Context | Level::Deployment, None) => {
                    let only = if after.domains.len() == 1 { after.domains.keys().next().cloned() } else { after.landscape.default_domain.clone() };
                    let Some(r) = domain.or(only).and_then(|d| after.domains.get(&d)).map(|d| d.root.clone()) else {
                        self.wrong(&x, "It has to say which `domain` it's of.");
                        continue;
                    };
                    r
                }
                _ => {
                    self.wrong(&x, "It has to say what it looks into, with `of`.");
                    continue;
                }
            };
            let by_id = self.text(&x, "id").and_then(|i| self.m.diagrams.get(i.trim()));
            let same = |d: &&Arc<Diagram>| d.scope == scope && plain_name(&d.name) == plain_name(&name) && !self.from.contains_key(&d.id);
            let old = by_id.or_else(|| self.m.diagrams.values().find(same)).cloned();
            let mut d = old.as_ref().map_or_else(|| Diagram { id: (self.new_id)(), order: last.get(&scope).copied().unwrap_or_default(), ..Default::default() }, |d| Diagram::clone(d));
            if !self.once(&x, &d.id.clone(), &name) {
                continue;
            }
            if old.is_none() {
                last.insert(scope.clone(), d.order + 1.0);
            }
            (d.name, d.level, d.scope) = (if old.as_ref().is_some_and(|o| redacted(&o.name) == name) { d.name } else { name.clone() }, level, scope.clone());
            if let Some(t) = self.text(&x, "description").filter(|t| redacted(&d.description) != *t) {
                d.description = t;
            }
            if let Some(e) = self.text(&x, "environment") {
                let at = x.get("environment").unwrap_or(x.clone());
                d.environment = if e.is_empty() { None } else { self.plain(&at, &e, "environment", |r| &r.environments) };
            } else if level == Level::Deployment && d.environment.is_none() {
                match after.environments.len() {
                    1 => d.environment = after.environments.keys().next().cloned(),
                    _ => self.wrong(&x, "It has to say which `environment` it shows."),
                }
            }
            let mut before = vec![];
            if let Some(g) = self.text(&x, "group") {
                d.group = if g.is_empty() { None } else {
                    Some(groups.entry((scope.clone(), plain_name(&g))).or_insert_with(|| {
                        let id = (self.new_id)();
                        before.push(Command::Put { record: Record::DiagramGroup(Arc::new(DiagramGroup { id: id.clone(), name: clean(&g), scope: scope.clone(), ..Default::default() })) });
                        id
                    }).clone())
                };
            }
            let shows = self.shows(&x, level, names, d.environment.as_ref(), after);
            let mut rest = vec![];
            let at: HashMap<Id, Id> = d.placements.values().map(|p| (p.object.clone(), p.id.clone())).collect();
            let mut later = vec![];
            if let Some(l) = &shows {
                let mut z = d.placements.values().map(|p| p.z + 1.0).fold(0.0, f64::max);
                for (o, place, open) in l {
                    let size = view::first_size(after.objects.get(o).map(|o| o.kind).unwrap_or_default());
                    let inside = || Inside { open: true, width: size[0], height: size[1], placements: BTreeMap::new(), edges: BTreeMap::new(), extra: Map::new() };
                    match (at.get(o).and_then(|p| d.placements.get_mut(p)), place) {
                        (Some(p), at) => {
                            if let Some([x, y, w, h]) = at {
                                let (w, h) = if *w > 0.0 { (*w, *h) } else { (size[0], size[1]) };
                                (p.x, p.y, p.width, p.height) = (*x, *y, w, h);
                            }
                            if *open && !p.inside.as_ref().is_some_and(|i| i.open) {
                                p.inside = Some(p.inside.take().map_or_else(inside, |i| Inside { open: true, ..i }));
                            }
                        }
                        (None, Some([x, y, w, h])) => {
                            let (w, h) = if *w > 0.0 { (*w, *h) } else { (size[0], size[1]) };
                            let p = Placement { id: (self.new_id)(), object: o.clone(), x: *x, y: *y, width: w, height: h, z, inside: open.then(inside), ..Default::default() };
                            z += 1.0;
                            d.placements.insert(p.id.clone(), p);
                        }
                        (None, None) => later.push(o.clone()),
                    }
                }
                if gone != Gone::Keep {
                    let there: HashSet<&Id> = l.iter().map(|s| &s.0).collect();
                    d.placements.retain(|_, p| there.contains(&p.object));
                    let left: HashSet<Id> = d.placements.keys().cloned().collect();
                    d.edges.retain(|_, e| left.contains(&e.from) && left.contains(&e.to));
                }
            }
            let lines = x.get("lines");
            let used = |_: &Connection| lines.is_none();
            let more = if !later.is_empty() { crate::architecture::lay_out(after, &d, &later, &used, self.new_id) } else if shows.is_some() && lines.is_none() { draw_lines(after, &d, &used, self.new_id) } else { vec![] };
            for c in more {
                match c {
                    Command::Place { placement, .. } => drop(d.placements.insert(placement.id.clone(), placement)),
                    Command::Show { edge, .. } => drop(d.edges.insert(edge.id.clone(), edge)),
                    c => rest.push(c),
                }
            }
            if let Some(l) = &lines {
                self.lines(l, &mut d, after, names, gone);
            }
            let act = match &old {
                None => {
                    self.commands.extend(before);
                    self.add(Record::Diagram(Arc::new(d)));
                    Action::New
                }
                Some(o) => {
                    let p = merge_patch(&inner(&**o), &inner(&d));
                    match p {
                        Value::Object(f) if !f.is_empty() && self.known == Known::Update => {
                            self.commands.extend(before);
                            self.commands.push(Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: f });
                            Action::Update
                        }
                        _ => Action::Keep,
                    }
                }
            };
            if act != Action::Keep {
                self.commands.extend(rest);
            }
            self.row(&x, Kind::Diagram, &name, act);
        }
    }

    /// What's on a diagram, and where.
    fn shows(&mut self, n: &Node<'a>, level: Level, names: &AllNames, environment: Option<&Id>, after: &Model) -> Option<Vec<Shown>> {
        let x = n.get("shows")?;
        let mut out: Vec<Shown> = vec![];
        let mut seen = HashSet::new();
        if !x.is_list() && !x.is_nothing() {
            self.wrong(&x, "What's shown is a list of names, each with its place behind it if you like, as in `- Shop: [0, 0]`.");
        }
        for i in x.items() {
            let single = i.v.as_object().filter(|o| o.len() == 1 && !o.contains_key("object")).and_then(|o| o.keys().next().cloned());
            let (name, at, open) = if let Some(t) = i.text() {
                (t, None, false)
            } else if let Some(k) = single {
                let at = i.get(&k);
                (k, at, false)
            } else {
                self.only(&i, &["object", "at", "open"]);
                let Some(t) = i.get("object").and_then(|o| o.text()) else {
                    self.wrong(&i, "It has to say which `object` it is.");
                    continue;
                };
                (t, i.get("at"), self.flag(&i, "open").unwrap_or(false))
            };
            let found = if level == Level::Deployment {
                // most often it's of the same environment
                let near = environment.map(|e| format!("{}/{name}", after.name_of(Kind::Environment, e)));
                match (names.deployed.find(&name, None), near.map(|n| names.deployed.find(&n, None))) {
                    (Found::Several(_), Some(Found::One(id))) => Found::One(id),
                    (f, _) => f,
                }
            } else {
                match names.things.find(&name, None) {
                    Found::None => names.groups.find(&name, None),
                    f => f,
                }
            };
            let Some(id) = self.refer(&i, &name, found) else { continue };
            if !seen.insert(id.clone()) {
                self.wrong(&i, format!("“{name}” is on it twice."));
                continue;
            }
            let place = match at {
                Some(a) if !a.is_nothing() => {
                    let l: Vec<f64> = a.items().iter().filter_map(|v| v.text()?.trim().parse::<f64>().ok()).filter(|v| v.is_finite() && v.abs() < 1e7).collect();
                    match (&l[..], a.items().len()) {
                        ([x, y], 2) => Some([*x, *y, 0.0, 0.0]),
                        ([x, y, w, h], 4) if *w > 0.0 && *h > 0.0 => Some([*x, *y, *w, *h]),
                        _ => {
                            self.wrong(&a, "A place is `[x, y]`, or `[x, y, width, height]`.");
                            None
                        }
                    }
                }
                _ => None,
            };
            out.push((id, place, open));
        }
        Some(out)
    }

    /// The connections on a diagram, and between what they're drawn.
    fn lines(&mut self, n: &Node<'a>, d: &mut Diagram, after: &Model, names: &AllNames, gone: Gone) {
        let at: HashMap<Id, Id> = d.placements.values().map(|p| (p.object.clone(), p.id.clone())).collect();
        let mut want: HashSet<(Id, Id, Id)> = HashSet::new();
        if !n.is_list() && !n.is_nothing() {
            self.wrong(n, "Lines are a list of connections, such as `- Web -> API`.");
        }
        for i in n.items() {
            if i.is_map() {
                self.only(&i, &["line", "from", "to", "route"]);
            }
            let Some(s) = i.text().or_else(|| i.get("line").and_then(|l| l.text())) else {
                self.wrong(&i, "It has to say which `line` it is.");
                continue;
            };
            let Some(id) = self.refer(&i, &s, names.line(&s, None)) else { continue };
            let Some(c) = after.connections.get(&id) else { continue };
            let end = |r: &mut Self, key: &str, own: &Id| -> Option<(Id, bool)> {
                let o = match i.get(key).and_then(|x| Some((x.text()?, x))) {
                    Some((s, x)) => {
                        let f = if d.level == Level::Deployment { match names.deployed.find(&s, None) { Found::None => names.things.find(&s, None), f => f } } else { names.object(&s, None) };
                        r.refer(&x, &s, f)?
                    }
                    None => own.clone(),
                };
                match at.get(&o) {
                    Some(p) => Some((p.clone(), o != *own)),
                    None => {
                        r.wrong(&i, format!("“{}” isn't on the diagram.", after.path_of(&o)));
                        None
                    }
                }
            };
            let (Some((from, a)), Some((to, b))) = (end(self, "from", &c.from), end(self, "to", &c.to)) else { continue };
            let route = self.word::<Route>(&i, "route", "curved, straight or orthogonal").and_then(|v| serde_json::from_value::<Route>(v).ok());
            let instance = |p: &Id| d.placements.get(p).and_then(|p| after.objects.get(&p.object)).is_some_and(|o| o.kind == ObjectKind::Instance);
            let lower = a && !instance(&from) || b && !instance(&to);
            want.insert((id.clone(), from.clone(), to.clone()));
            match d.edges.values_mut().find(|e| e.connection == id && e.from == from && e.to == to) {
                Some(e) => e.route = route.unwrap_or(if i.is_map() { Route::Curved } else { e.route }),
                None => {
                    let e = EdgeView { id: (self.new_id)(), connection: id, from, to, route: route.unwrap_or_default(), lower, ..Default::default() };
                    d.edges.insert(e.id.clone(), e);
                }
            }
        }
        if gone != Gone::Keep {
            d.edges.retain(|_, e| want.contains(&(e.connection.clone(), e.from.clone(), e.to.clone())));
        }
    }

    // ----------------------------------------------------------------------------- flows

    fn flows(&mut self, n: &Node<'a>, after: &Model, names: &AllNames) {
        self.listed.insert(Kind::Flow);
        for (i, (name, x)) in self.things(n).into_iter().enumerate() {
            self.only(&x, &["id", "name", "on", "description", "steps"]);
            let Some(on) = self.text(&x, "on").filter(|s| !s.is_empty()) else {
                self.wrong(&x, "It has to say which diagram it's told `on`.");
                continue;
            };
            let at = x.get("on").unwrap_or(x.clone());
            let Some(diagram) = self.refer(&at, &on, names.diagrams.find(&on, None)) else { continue };
            let by_id = self.text(&x, "id").and_then(|i| self.m.flows.get(i.trim()));
            let same = |f: &&Arc<Flow>| f.diagram == diagram && plain_name(&f.name) == plain_name(&name) && !self.from.contains_key(&f.id);
            let old = by_id.or_else(|| self.m.flows.values().find(same)).cloned();
            let id = old.as_ref().map_or_else(&mut *self.new_id, |f| f.id.clone());
            if !self.once(&x, &id, &name) {
                continue;
            }
            let steps = x.get("steps").map(|s| self.steps(&s, after, names, 0));
            let mut want = vec![("name", json!(name)), ("diagram", json!(diagram))];
            want.extend(self.text(&x, "description").map(|t| ("description", json!(t))));
            let act = match &old {
                Some(f) => {
                    if let Some(mut s) = steps.filter(|s| !same_steps(after, s, &f.steps)) {
                        keep_ids(&mut s, &f.steps);
                        want.push(("steps", inner(&s)));
                    }
                    let f = differing(&inner(&**f), want, &[]);
                    self.patch(Kind::Flow, &id, f)
                }
                None => {
                    let order = after.flows.values().filter(|f| f.diagram == diagram).map(|f| f.order + 1.0).fold(0.0, f64::max) + i as f64;
                    let description = self.text(&x, "description").unwrap_or_default();
                    self.add(Record::Flow(Arc::new(Flow { id, name: name.clone(), diagram, description, order, steps: steps.unwrap_or_default(), ..Default::default() })));
                    Action::New
                }
            };
            self.row(&x, Kind::Flow, &name, act);
        }
    }

    /// Steps that tell another flow can only be told once all flows are there.
    fn subflows(&mut self, docs: &[Node<'a>], after: &Model, names: &AllNames) {
        for n in docs {
            let Some(x) = n.get("flows") else { continue };
            for (_, x) in self.things(&x) {
                let Some(id) = self.from.iter().find(|(id, f)| f.said == x.said && f.file() == x.file() && after.flows.contains_key(*id)).map(|f| f.0.clone()) else { continue };
                let Some(s) = x.get("steps") else { continue };
                let mut steps = after.flows[&id].steps.clone();
                if self.led(&s, &mut steps, names) {
                    let known = self.m.flows.contains_key(&id);
                    if known && self.known == Known::Keep || self.m.flows.get(&id).is_some_and(|f| same_steps(after, &steps, &f.steps)) {
                        // that it leads nowhere was only so until now
                        self.commands.retain(|c| !matches!(c, Command::Patch { kind: Kind::Flow, id: i, fields } if *i == id && fields.len() == 1 && fields.contains_key("steps")));
                        let changed = self.commands.iter().any(|c| matches!(c, Command::Patch { kind: Kind::Flow, id: i, .. } if *i == id));
                        if !changed {
                            let place = x.place();
                            self.out.rows.iter_mut().filter(|r| r.kind == Kind::Flow && r.path == place).for_each(|r| r.action = Action::Keep);
                        }
                        continue;
                    }
                    self.commands.push(Command::Patch { kind: Kind::Flow, id, fields: Map::from_iter([("steps".to_string(), inner(&steps))]) });
                }
            }
        }
    }

    /// Puts the flows in that steps lead to. Says whether there were any.
    fn led(&mut self, n: &Node<'a>, steps: &mut [Step], names: &AllNames) -> bool {
        let mut any = false;
        for (x, s) in n.items().into_iter().zip(steps) {
            match &mut s.kind {
                StepKind::Subflow { flow } => {
                    if let Some(t) = self.text(&x, "flow").filter(|t| !t.is_empty()) {
                        let at = x.get("flow").unwrap_or(x.clone());
                        *flow = self.refer(&at, &t, names.flows.find(&t, None));
                        any = true;
                    }
                }
                StepKind::Alternate { paths } | StepKind::Parallel { paths } => {
                    let all = x.get("either").or_else(|| x.get("together"));
                    for (p, x) in paths.iter_mut().zip(all.map(|a| a.items()).unwrap_or_default()) {
                        any |= x.get("steps").is_some_and(|s| self.led(&s, &mut p.steps, names));
                    }
                }
                _ => {}
            }
        }
        any
    }

    fn steps(&mut self, n: &Node<'a>, m: &Model, names: &AllNames, deep: usize) -> Vec<Step> {
        let mut out = vec![];
        if !n.is_list() && !n.is_nothing() {
            self.wrong(n, "Steps are a list, such as `- Web -> API: Asks for prices`.");
        }
        if deep >= crate::architecture::MAX_PATH_DEPTH {
            self.wrong(n, "The paths are too deep in each other.");
            return out;
        }
        for i in n.items() {
            let single = i.v.as_object().filter(|o| o.len() == 1).and_then(|o| o.iter().next()).filter(|(k, v)| k.contains(ARROW) && (v.is_string() || v.is_null() || v.is_number()));
            let way = i.text().or_else(|| single.map(|(k, v)| match v { Value::String(s) if !s.is_empty() => format!("{k}: {s}"), Value::Number(n) => format!("{k}: {n}"), _ => k.clone() }));
            let mut s = Step { id: (self.new_id)(), title: String::new(), detail: String::new(), kind: StepKind::Information, extra: Map::new() };
            if let Some(w) = way {
                // with the name of it by itself first, as that's how it was written
                let ends = single.and_then(|(k, v)| { let (a, b, t) = told_way(names, k)?; t.is_empty().then(|| (a, b, v.as_str().map_or_else(|| if v.is_null() { String::new() } else { v.to_string() }, Into::into))) }).or_else(|| told_way(names, &w));
                match ends {
                    Some((from, to, title)) => {
                        let line = only_line(names, m, Some(&from), Some(&to), false);
                        s.title = title;
                        s.kind = StepKind::Message { connection: line, from: Some(from), to: Some(to), response: false };
                    }
                    None if w.contains(ARROW) => {
                        let (a, b) = w.split_once(ARROW).unwrap_or_default();
                        let b = b.split(": ").next().unwrap_or(b);
                        self.refer(&i, a, names.object(a, None));
                        self.refer(&i, b, names.object(b, None));
                    }
                    None => s.title = w,
                }
                out.push(s);
                continue;
            }
            self.only(&i, &["introduction", "information", "conclusion", "in", "from", "to", "line", "answer", "either", "together", "flow", "title", "detail"]);
            s.title = self.text(&i, "title").unwrap_or_default();
            s.detail = self.text(&i, "detail").unwrap_or_default();
            let object = |r: &mut Self, k: &str| -> Option<Id> {
                let t = r.text(&i, k).filter(|t| !t.is_empty())?;
                let at = i.get(k).unwrap_or(i.clone());
                r.refer(&at, &t, names.object(&t, None))
            };
            let told = ["introduction", "information", "conclusion"].into_iter().find(|k| i.get(k).is_some());
            if let Some(k) = told {
                s.title = self.text(&i, k).unwrap_or_default();
                s.kind = match k {
                    "introduction" => StepKind::Introduction,
                    "conclusion" => StepKind::Conclusion,
                    _ => StepKind::Information,
                };
            } else if i.get("in").is_some() {
                s.kind = StepKind::Process { object: object(self, "in") };
            } else if i.get("flow").is_some() {
                // which one is looked for once all are there
                s.kind = StepKind::Subflow { flow: None };
            } else if let Some((k, x)) = ["either", "together"].into_iter().find_map(|k| Some((k, i.get(k)?))) {
                let mut paths = vec![];
                for p in x.items() {
                    self.only(&p, &["path", "steps"]);
                    let name = self.text(&p, "path").unwrap_or_default();
                    let steps = p.get("steps").map(|s| self.steps(&s, m, names, deep + 1)).unwrap_or_default();
                    paths.push(Path { id: (self.new_id)(), name, steps, extra: Map::new() });
                }
                if !x.is_list() {
                    self.wrong(&x, "The ways are a list, each with a `path` and `steps`.");
                }
                s.kind = if k == "either" { StepKind::Alternate { paths } } else { StepKind::Parallel { paths } };
            } else if i.get("from").is_some() || i.get("to").is_some() {
                let (from, to) = (object(self, "from"), object(self, "to"));
                let response = self.flag(&i, "answer").unwrap_or(false);
                let connection = match i.get("line") {
                    Some(l) => l.text().filter(|t| !t.is_empty()).and_then(|t| self.refer(&l, &t, names.line(&t, None))),
                    None => only_line(names, m, from.as_ref(), to.as_ref(), response),
                };
                s.kind = StepKind::Message { connection, from, to, response };
            } else {
                self.wrong(&i, "A step says `from` and `to`, or `in` what something happens, or one of `introduction`, `information`, `conclusion`, `either`, `together` and `flow`.");
            }
            out.push(s);
        }
        out
    }

    // ------------------------------------------------------------------------- decisions

    fn decisions(&mut self, n: &Node<'a>, names: &AllNames) {
        self.listed.insert(Kind::Decision);
        let mut next = self.m.decisions.values().map(|d| d.number.saturating_add(1)).max().unwrap_or(1);
        let things = self.things(n);
        let given: HashSet<u32> = things.iter().filter_map(|(_, x)| x.get("number")?.text()?.trim().parse().ok()).collect();
        for (title, x) in things {
            self.only(&x, &["id", "name", "number", "status", "date", "author", "summary", "context", "decision", "notes", "links", "about", "diagrams", "decisions"]);
            let by_id = self.text(&x, "id").and_then(|i| self.m.decisions.get(i.trim()));
            let number = self.number(&x, "number");
            let same = |d: &&Arc<Decision>| (plain_name(&d.title) == plain_name(&title) || plain_name(&redacted(&d.title)) == plain_name(&title)) && !self.from.contains_key(&d.id);
            let mut all: Vec<&Arc<Decision>> = self.m.decisions.values().filter(same).collect();
            all.sort_by_key(|d| (Some(d.number) != number, d.number));
            let old = by_id.or(all.first().copied()).cloned();
            let id = old.as_ref().map_or_else(&mut *self.new_id, |d| d.id.clone());
            if !self.once(&x, &id, &title) {
                continue;
            }
            let mut want = vec![("title", json!(title))];
            for k in ["summary", "context", "decision", "notes", "author"] {
                want.extend(self.text(&x, k).map(|t| (k, json!(t))));
            }
            if let Some(d) = self.text(&x, "date") {
                let fine = d.is_empty() || chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d").is_ok();
                if fine { want.push(("date", if d.is_empty() { Value::Null } else { json!(d) })) } else { self.wrong(&x.get("date").unwrap_or(x.clone()), "A date is written as in 2026-12-31.") }
            }
            want.extend(self.word::<crate::architecture::DecisionStatus>(&x, "status", "draft, accepted, rejected, superseded or deprecated").map(|v| ("status", v)));
            want.extend(self.links(&x, old.as_ref().map_or(&[][..], |o| &o.links)).map(|v| ("links", v)));
            if let Some(l) = self.list(&x, "about") {
                let one = |r: &mut Self, s: &str, x: &Node| { let f = match names.object(s, None) { Found::None => names.groups.find(s, None), f => f }; r.refer(x, s, f) };
                want.push(("objects", l.iter().filter_map(|(s, x)| one(self, s, x)).collect()));
            }
            if let Some(l) = self.list(&x, "diagrams") {
                want.push(("diagrams", l.iter().filter_map(|(s, x)| self.refer(x, s, names.diagrams.find(s, None))).collect()));
            }
            let act = match &old {
                Some(d) => {
                    if let Some(n) = number.filter(|n| *n != d.number) {
                        want.push(("number", json!(n)));
                    }
                    // what's gone is nothing that somebody took off it
                    let there = |k: Kind, l: &[Id]| json!(l.iter().filter(|i| self.m.get(k, i).is_some()).collect::<Vec<_>>());
                    let (objects, diagrams) = (there(Kind::Object, &d.objects), there(Kind::Diagram, &d.diagrams));
                    want.retain(|(k, v)| !(*k == "objects" && *v == objects || *k == "diagrams" && *v == diagrams));
                    let f = differing(&inner(&**d), want, &[("status", "draft")]);
                    self.patch(Kind::Decision, &id, f)
                }
                None => {
                    let n = number.unwrap_or_else(|| {
                        while given.contains(&next) {
                            next = next.saturating_add(1);
                        }
                        next = next.saturating_add(1);
                        next - 1
                    });
                    let mut v = Map::from_iter([("id".to_string(), json!(id)), ("number".into(), json!(n))]);
                    want.into_iter().filter(|w| !w.1.is_null()).for_each(|(k, x)| drop(v.insert(k.into(), x)));
                    match serde_json::from_value::<Decision>(Value::Object(v)) {
                        Ok(d) => self.add(Record::Decision(Arc::new(d))),
                        Err(e) => self.wrong(&x, format!("{e}.")),
                    }
                    Action::New
                }
            };
            self.row(&x, Kind::Decision, &title, act);
        }
    }

    /// Which others a decision goes back to, once all are there.
    fn decided_before(&mut self, docs: &[Node<'a>]) {
        let mut numbers: HashMap<u32, Id> = self.m.decisions.values().map(|d| (d.number, d.id.clone())).collect();
        for c in &self.commands {
            if let Command::Put { record: Record::Decision(d) } = c {
                numbers.insert(d.number, d.id.clone());
            }
        }
        for n in docs.iter().filter_map(|n| n.get("decisions")) {
            for (_, x) in self.things(&n) {
                let Some(l) = self.list(&x, "decisions") else { continue };
                let Some(id) = self.from.iter().find(|(_, f)| f.said == x.said && f.file() == x.file()).map(|f| f.0.clone()) else { continue };
                let mut ids: Vec<Id> = vec![];
                for (s, x) in l {
                    match s.trim().trim_start_matches('#').parse::<u32>().ok().and_then(|n| numbers.get(&n)) {
                        Some(d) => ids.push(d.clone()),
                        None => self.wrong(&x, format!("There's no decision with the number {s}.")),
                    }
                }
                let was = self.m.decisions.get(&id).map(|d| d.decisions.iter().filter(|x| self.m.decisions.contains_key(*x)).cloned().collect::<Vec<_>>()).unwrap_or_default();
                if was != ids {
                    let new = !self.m.decisions.contains_key(&id);
                    // a new one is written whole, as it may be decided already
                    let put = self.commands.iter_mut().find_map(|c| if let Command::Put { record: Record::Decision(d) } = c { (d.id == id).then_some(d) } else { None });
                    if let (true, Some(d)) = (new, put) {
                        Arc::make_mut(d).decisions = ids;
                    } else if self.known == Known::Update {
                        self.commands.push(Command::Patch { kind: Kind::Decision, id, fields: Map::from_iter([("decisions".to_string(), json!(ids))]) });
                    }
                }
            }
        }
    }

    // ----------------------------------------------------------------------------- rules

    fn rules(&mut self, n: &Node<'a>, names: &AllNames, tag_groups: &HashMap<String, Id>, out: &mut Map<String, Value>) {
        let all = &self.m.landscape.rules;
        for (i, (name, x)) in self.things(n).into_iter().enumerate() {
            let own = ["name", "severity", "why", "off", "except", "set"];
            let from = self.text(&x, "set").unwrap_or_default();
            let free = |r: &(&Id, &Rule)| !self.from.contains_key(r.0);
            let old = all.iter().filter(free).find(|r| plain_name(&r.1.name) == plain_name(&name)).or_else(|| all.iter().filter(free).find(|r| !from.is_empty() && r.1.from == from)).map(|r| (r.0.clone(), r.1.clone()));
            let id = old.as_ref().map_or_else(&mut *self.new_id, |o| o.0.clone());
            if !self.once(&x, &id, &name) {
                continue;
            }
            let v: Map<String, Value> = x.v.as_object().into_iter().flatten().filter(|(k, _)| !own.contains(&k.as_str())).map(|(k, v)| (k.clone(), typed_json(k, v))).collect();
            if v.get("kind").is_none() {
                self.wrong(&x, "It has to say what `kind` of a rule it is, such as `has` or `uses`.");
                continue;
            }
            let mut what = match serde_json::from_value::<What>(Value::Object(v)) {
                Ok(w) => w,
                Err(e) => {
                    self.wrong(&x, format!("This rule can't be understood: {e}."));
                    continue;
                }
            };
            for (k, s) in what.refers() {
                let found = match k {
                    Kind::Object => match names.object(s, None) { Found::None => names.groups.find(s, None), f => f },
                    Kind::Tag => self.tags.find(s, None),
                    k => {
                        let l = match k { Kind::Domain => &self.domains, Kind::Team => &self.teams, Kind::TagGroup => tag_groups, _ => &self.technologies };
                        l.get(&plain_name(s)).cloned().map_or(Found::None, Found::One)
                    }
                };
                if let Some(id) = self.refer(&x, &s.clone(), found) {
                    *s = id;
                }
            }
            let severity = self.word::<crate::architecture::findings::Severity>(&x, "severity", "high, medium or low").and_then(|v| serde_json::from_value(v).ok());
            let mut r = old.as_ref().map(|o| o.1.clone()).unwrap_or_else(|| Rule { order: all.values().map(|r| r.order + 1.0).fold(0.0, f64::max) + i as f64, ..Default::default() });
            (r.name, r.severity) = (name.clone(), severity.unwrap_or(r.severity));
            if let Some(w) = self.text(&x, "why").filter(|w| redacted(&r.why) != *w) {
                r.why = w;
            }
            r.off = self.flag(&x, "off").unwrap_or(r.off);
            if !from.is_empty() {
                r.from = from;
            }
            let of_code = what.is_of_code();
            r.check = Check::Known(what.into());
            if let Some(e) = x.get("except") {
                if !e.is_list() && !e.is_nothing() {
                    self.wrong(&e, "Exceptions are a list, each with `what` and `because`.");
                    continue;
                }
                let mut now = BTreeMap::new();
                for e in e.items() {
                    self.only(&e, &["what", "because"]);
                    let (Some(s), Some(reason)) = (self.text(&e, "what"), self.text(&e, "because").filter(|s| !s.trim().is_empty())) else {
                        self.wrong(&e, "An exception says `what` it's about, and `because` of what.");
                        continue;
                    };
                    let key = if of_code { Some(s) } else { self.refer(&e, &s, match names.either(&s) { Found::None => names.groups.find(&s, None), f => f }) };
                    let Some(key) = key else { continue };
                    let was = r.except.get(&key).filter(|w| w.reason == reason || redacted(&w.reason) == reason).cloned();
                    now.insert(key, was.unwrap_or(Except { reason, author: String::new(), time: self.time, extra: Map::new() }));
                }
                // what's gone isn't written, so nobody took it away
                let gone = |k: &String| of_code == (self.m.objects.contains_key(k) || self.m.connections.contains_key(k));
                now.extend(std::mem::take(&mut r.except).into_iter().filter(|(k, _)| gone(k)));
                r.except = now;
            }
            if let Some(t) = r.trouble(self.m).filter(|t| t.key == "arch.rule_pattern" || t.key == "arch.rule_empty") {
                self.wrong(&x, format!("This rule can't be told, as {}.", t.plain()));
            }
            let was = old.as_ref().map_or(json!({}), |o| inner(&o.1));
            let p = merge_patch(&was, &inner(&r));
            let same = p.as_object().is_some_and(Map::is_empty);
            let act = match (same, old.is_some()) {
                (_, false) => Action::New,
                (false, true) if self.known == Known::Update => Action::Update,
                _ => Action::Keep,
            };
            if act != Action::Keep {
                out.insert(id, p);
            }
            self.row(&x, Kind::Landscape, &format!("Rule {name}"), act);
        }
    }

    // ------------------------------------------------------------------------ what's gone

    /// Takes out what's in none of the lists that are in the files. Where they have no list of something, nothing is known about it.
    fn take_out(&mut self, gone: Gone, repositories: bool, rules: bool, first: Option<Id>) {
        let m = self.m;
        let mut top: Vec<&Arc<Object>> = vec![];
        for o in m.objects.values().filter(|o| o.kind != ObjectKind::Root && !self.objects.contains_key(&o.id)) {
            let up = o.group_parent.clone().filter(|_| o.kind == ObjectKind::Group).or_else(|| o.parent.clone()).unwrap_or_default();
            if self.whole.contains(&(up, o.kind)) {
                top.push(o);
            }
        }
        let mut out: Vec<(Kind, Id)> = top.iter().map(|o| (Kind::Object, o.id.clone())).collect();
        let listed = |k: Kind| self.listed.contains(&k);
        let new = |id: &Id| !self.from.contains_key(id);
        for c in m.connections.values().filter(|c| new(&c.id) && (listed(Kind::Connection) || self.lined.contains(&c.from))) {
            out.push((Kind::Connection, c.id.clone()));
        }
        let used: HashSet<&Id> = m.objects.values().flat_map(|o| &o.technologies).chain(m.connections.values().flat_map(|c| &c.technologies)).collect();
        macro_rules! rest {
            ($($kind:ident $list:ident),*) => { $(if listed(Kind::$kind) {
                out.extend(m.$list.values().filter(|r| new(&r.id)).map(|r| (Kind::$kind, r.id.clone())));
            })* };
        }
        rest!(Team teams, TagGroup tag_groups, Technology technologies, Domain domains, Environment environments, Diagram diagrams, Flow flows, Decision decisions);
        // one that's used and isn't listed only comes with the app
        out.retain(|(k, id)| *k != Kind::Technology || !used.contains(id));
        if listed(Kind::TagGroup) {
            out.extend(m.tags.values().filter(|t| new(&t.id) && !new(&t.group)).map(|t| (Kind::Tag, t.id.clone())));
        }
        out.retain(|(k, id)| {
            let decided = *k == Kind::Decision && m.decisions.get(id).is_some_and(|d| !crate::architecture::is_open(d));
            if decided {
                self.out.notes.push(Issue { message: format!("“{}” isn't in the files. It was decided, so it stays. It can be marked as superseded.", m.name_of(*k, id)), ..Default::default() });
            }
            // and neither goes what something in the files still needs, as it'd be lost there without a word
            let meant = !decided && self.meant.contains(id);
            if meant {
                self.out.notes.push(Issue { message: format!("“{}” isn't in its list, but something in the files refers to it, so it stays.", m.name_of(*k, id)), ..Default::default() });
            }
            !decided && !meant
        });
        if out.iter().filter(|o| o.0 == Kind::Domain).count() == m.domains.len() && !self.commands.iter().any(|c| matches!(c, Command::Put { record: Record::Domain(_) })) {
            out.retain(|o| o.0 != Kind::Domain);
        }
        // all that would go, with what's in it
        let mut all: BTreeMap<Kind, HashSet<Id>> = BTreeMap::new();
        for (k, id) in &out {
            for (k, id) in m.get(*k, id).iter().flat_map(|r| crate::architecture::gone_with(m, r)) {
                // what's found elsewhere now only moved
                if new(&id) {
                    all.entry(k).or_default().insert(id);
                }
            }
        }
        let count = |k: Kind| match k {
            Kind::Object => m.objects.values().filter(|o| o.kind != ObjectKind::Root).count(),
            Kind::Connection => m.connections.len(),
            Kind::Diagram => m.diagrams.len(),
            Kind::Flow => m.flows.len(),
            Kind::Decision => m.decisions.len(),
            Kind::Technology => m.technologies.len(),
            Kind::Team => m.teams.len(),
            Kind::Tag => m.tags.len(),
            Kind::Environment => m.environments.len(),
            Kind::Domain => m.domains.len(),
            Kind::TagGroup => m.tag_groups.len(),
            _ => usize::MAX,
        };
        let mut old: Vec<(String, usize, usize)> = all.iter().map(|(k, l)| (crate::architecture::history::kind_id(*k), l.len(), count(*k))).collect();
        // these are in the landscape itself
        let gone_rules: Vec<&Rule> = m.landscape.rules.iter().filter(|r| rules && !self.from.contains_key(r.0) && r.1.what().is_some() && !r.1.is_adrift(m)).map(|r| r.1).collect();
        old.push(("rule".into(), gone_rules.len(), m.landscape.rules.len()));
        if gone != Gone::Force {
            for (word, n, of) in old {
                if n >= MANY && n * PART > of {
                    self.out.issues.push(Issue { message: format!("This would take out {n} of {of} records of the kind {word}, which is more than a quarter. Is a file missing, or cut off? If it's meant, it has to be forced."), ..Default::default() });
                }
            }
        }
        // what's shown first can't be what goes
        if let (Some(f), Some(d)) = (first, &m.landscape.default_domain) && out.contains(&(Kind::Domain, d.clone())) {
            self.commands.push(Command::Patch { kind: Kind::Landscape, id: m.landscape.id.clone(), fields: Map::from_iter([("defaultDomain".to_string(), json!(f))]) });
        }
        let own: HashSet<Id> = out.iter().map(|o| o.1.clone()).collect();
        // what's in something else that goes is gone by then
        let with: HashSet<Id> = out.iter().flat_map(|(k, id)| m.get(*k, id).iter().flat_map(|r| crate::architecture::gone_with(m, r)).filter(|(_, x)| x != id).map(|x| x.1).collect::<Vec<_>>()).collect();
        out.retain(|(_, id)| !with.contains(id));
        debug_assert!(own.len() >= out.len());
        out.sort_by_key(|(k, _)| match k { Kind::Flow => 0, Kind::Diagram => 1, Kind::Connection => 2, _ => 3 });
        for (k, id) in out {
            self.out.rows.push(Row { path: String::new(), kind: k, name: m.name_of(k, &id), action: Action::Gone });
            self.commands.push(Command::Delete { kind: k, id });
        }
        if repositories {
            let used: HashSet<&Id> = m.objects.values().flat_map(|o| &o.places).map(|p| &p.repository).collect();
            let old: Map<String, Value> = m.landscape.code.repositories.keys().filter(|r| new(r) && !used.contains(r)).map(|r| (r.clone(), Value::Null)).collect();
            if !old.is_empty() {
                self.commands.push(Command::Patch { kind: Kind::Landscape, id: m.landscape.id.clone(), fields: Map::from_iter([("code".to_string(), json!({ "repositories": old }))]) });
            }
        }
        for r in gone_rules {
            self.out.rows.push(Row { path: String::new(), kind: Kind::Landscape, name: format!("Rule {}", r.name), action: Action::Gone });
        }
    }
}

/// What's written as a text and is a number or yes and no in a rule.
fn typed_json(key: &str, v: &Value) -> Value {
    match (key, v) {
        ("most", Value::String(s)) => s.trim().parse::<u32>().map_or_else(|_| v.clone(), |n| json!(n)),
        ("only" | "not" | "external" | "usedFromOutside", Value::String(s)) => match s.as_str() {
            "true" | "yes" => json!(true),
            "false" | "no" => json!(false),
            _ => v.clone(),
        },
        // one value where a list is wanted
        ("kinds" | "subtypes" | "objects" | "tags" | "groups" | "domains" | "teams" | "technologies" | "status" | "needs" | "rings" | "modules" | "relations", Value::String(s)) => json!([s]),
        (_, Value::Object(o)) => Value::Object(o.iter().map(|(k, v)| (k.clone(), typed_json(k, v))).collect()),
        (_, Value::Null) => json!(""),
        _ => v.clone(),
    }
}

/// Steps without their ids, to compare them.
fn bare(l: &[Step]) -> Value {
    fn walk(v: &mut Value) {
        match v {
            Value::Object(o) => {
                o.remove("id");
                o.retain(|_, v| !is_empty(v));
                o.values_mut().for_each(walk);
            }
            Value::Array(l) => l.iter_mut().for_each(walk),
            Value::String(s) => *s = redacted(s),
            _ => {}
        }
    }
    let mut v = inner(&l);
    walk(&mut v);
    v
}

/// Whether they're the same but for ids, and for what steps are about that's gone.
fn same_steps(m: &Model, a: &[Step], b: &[Step]) -> bool {
    let let_go = |l: &[Step]| { let mut l = l.to_vec(); l.iter_mut().for_each(|s| crate::architecture::flows::sever(m, s)); bare(&l) };
    bare(a) == bare(b) || let_go(a) == let_go(b)
}

/// Gives steps that are as they were the ids that they had, and the others those at the same place.
fn keep_ids(now: &mut [Step], was: &[Step]) {
    let old: Vec<Value> = was.iter().map(|s| bare(std::slice::from_ref(s))).collect();
    let mut used = vec![false; was.len()];
    let mut left = vec![];
    for (i, s) in now.iter_mut().enumerate() {
        let own = bare(std::slice::from_ref(s));
        match (0..was.len()).find(|j| !used[*j] && old[*j] == own) {
            Some(j) => {
                used[j] = true;
                *s = was[j].clone();
            }
            None => left.push(i),
        }
    }
    for i in left {
        if used.get(i) == Some(&false) {
            used[i] = true;
            now[i].id = was[i].id.clone();
        }
    }
}
