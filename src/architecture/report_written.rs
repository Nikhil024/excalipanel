//! Contracts, channels and documents as chapters of a report. What's in a contract is a list of its operations: its text is for programs, and
//! is in the exports for these.

use super::report::{Bit, Maker, Piece, Section, web_address};
use super::{Id, Kind, Model, Scope, contracts, documents, plain_name};
use std::collections::BTreeSet;

/// How many operations of a contract are listed.
const MOST: usize = 300;

/// Those that are about something in a part. All of them for the whole landscape.
pub(super) fn told_of(m: &Model, scope: &Scope, objects: &BTreeSet<Id>, diagrams: &BTreeSet<Id>) -> Vec<(Kind, Id)> {
    let all = *scope == Scope::Landscape;
    let has = |l: &[&[Id]]| all || l.iter().any(|l| l.iter().any(|o| objects.contains(o)));
    let mut out: Vec<(Kind, Id)> = m.contracts.values().filter(|c| has(&[&c.providers, &c.consumers])).map(|c| (Kind::Contract, c.id.clone())).collect();
    out.extend(m.channels.values().filter(|c| has(&[&c.producers, &c.consumers, c.object.as_slice()])).map(|c| (Kind::Channel, c.id.clone())));
    out.extend(m.documents.values().filter(|d| has(&[&d.objects]) || d.diagrams.iter().any(|x| diagrams.contains(x))).map(|d| (Kind::Document, d.id.clone())));
    out
}

fn text(s: impl Into<String>) -> Vec<Bit> {
    vec![Bit::Text(s.into())]
}

impl Maker<'_> {
    fn those(&self, kind: Kind) -> Vec<Id> {
        let mut out: Vec<Id> = self.here.iter().filter(|h| h.0 == kind).map(|h| h.1.clone()).collect();
        out.sort_by_cached_key(|i| (plain_name(&self.name(kind, i)), i.clone()));
        out
    }

    /// What an object has a part in, among its facts.
    pub fn parts_in(&mut self, id: &Id, facts: &mut Vec<(&'static str, Vec<Bit>)>) {
        let m = self.m;
        let contracts = |x: &Self, of: fn(&super::Contract) -> &[Id]| x.those(Kind::Contract).into_iter().filter(|c| of(&m.contracts[c]).contains(id)).collect::<Vec<_>>();
        let channels = |x: &Self, of: fn(&super::Channel) -> &[Id]| x.those(Kind::Channel).into_iter().filter(|c| of(&m.channels[c]).contains(id)).collect::<Vec<_>>();
        if m.contracts.is_empty() && m.channels.is_empty() && m.documents.is_empty() {
            return;
        }
        let lists = [
            ("Offers", Kind::Contract, contracts(self, |c| &c.providers)),
            ("Uses the contracts", Kind::Contract, contracts(self, |c| &c.consumers)),
            ("Puts messages into", Kind::Channel, channels(self, |c| &c.producers)),
            ("Takes messages from", Kind::Channel, channels(self, |c| &c.consumers)),
            ("Documents", Kind::Document, self.those(Kind::Document).into_iter().filter(|d| m.documents[d].objects.contains(id)).collect()),
        ];
        for (title, kind, l) in lists {
            if !l.is_empty() {
                facts.push((title, self.all(kind, &l)));
            }
        }
    }

    pub fn written_chapters(&mut self, sections: &mut Vec<Section>) {
        let m = self.m;
        let chapter = |title: &str| Section { level: 1, title: title.into(), about: None, body: vec![] };
        let all = self.those(Kind::Contract);
        if !all.is_empty() {
            sections.push(chapter("Contracts"));
        }
        for id in all {
            let c = &m.contracts[&id];
            let mut facts = vec![("Kind", text(c.kind.name()))];
            if !c.version.is_empty() {
                facts.push(("Version", text(self.say(&c.version))));
            }
            for (title, l) in [("Offered by", &c.providers), ("Used by", &c.consumers)] {
                if !l.is_empty() {
                    facts.push((title, self.all(Kind::Object, l)));
                }
            }
            for s in &c.servers {
                let about = self.say(&s.description);
                // a server needn't be a page, but what can't be for others is left out
                let url = web_address(&s.url, self.redact).map(|u| Bit::Web(u, s.url.clone())).or_else(|| (!self.redact).then(|| Bit::Text(s.url.clone())));
                if let Some(u) = url {
                    facts.push(("Server", [vec![u], if about.is_empty() { vec![] } else { text(format!(", {about}")) }].concat()));
                }
            }
            if let Some(u) = web_address(&c.url, self.redact) {
                facts.push(("To look at", vec![Bit::Web(u.clone(), u)]));
            }
            let mut body = vec![Piece::Facts(facts)];
            body.extend(self.written(&c.description));
            match c.outline() {
                _ if c.is_empty() => {}
                Ok(o) => {
                    let head = |l: &[&str]| l.iter().map(|x| text(*x)).collect::<Vec<_>>();
                    let mut rows = vec![head(&["Operation", "What it does", "Part of"])];
                    let items = o.groups.iter().flat_map(|g| g.items.iter().map(move |i| (g, i)));
                    rows.extend(items.take(MOST).map(|(g, i)| {
                        let about = if i.summary.is_empty() { i.about.lines().next().unwrap_or_default() } else { &i.summary };
                        vec![text(self.say_name(&format!("{} {}", i.verb, i.name))), text(self.say(about)), text(self.say_name(&g.name))]
                    }));
                    if rows.len() > 1 {
                        body.push(Piece::Table(rows));
                    }
                    if o.items() > MOST {
                        body.push(Piece::Line(text(format!("And {} more.", o.items() - MOST))));
                    }
                }
                Err(e) => body.push(Piece::Line(text(format!("What's in it can't be read. {}", self.say(&e.to_string()))))),
            }
            sections.push(Section { level: 2, title: self.name(Kind::Contract, &id), about: Some((Kind::Contract, id)), body });
        }
        let all = self.those(Kind::Channel);
        if !all.is_empty() {
            sections.push(chapter("Channels"));
        }
        for id in all {
            let c = &m.channels[&id];
            let mut facts = vec![("Broker", text(c.broker.name()))];
            if !c.topic.is_empty() {
                facts.push(("Topic", text(self.say_name(&c.topic))));
            }
            for (title, l) in [("Who puts in", &c.producers), ("Who takes out", &c.consumers)] {
                let l = if l.is_empty() { text("nobody") } else { self.all(Kind::Object, l) };
                facts.push((title, l));
            }
            if let Some(o) = &c.object {
                let l = self.all(Kind::Object, std::slice::from_ref(o));
                facts.push(("On diagrams as", l));
            }
            let mut body = vec![];
            if !c.schema.trim().is_empty() {
                facts.push(("Format", text(c.format.name())));
            }
            body.push(Piece::Facts(facts));
            body.extend(self.written(&c.description));
            if let Ok(o) = contracts::message(c.format, &c.schema) {
                let mut rows = vec![["Field", "Type", "Needed", "About"].iter().map(|x| text(*x)).collect::<Vec<_>>()];
                let own = o.groups.iter().flat_map(|g| &g.items).flat_map(|i| &i.parts).flat_map(|p| &p.fields).map(|f| (String::new(), f));
                let types = o.types.iter().flat_map(|(n, t)| t.fields.iter().map(move |f| (format!("{n}."), f)));
                for (of, f) in own.chain(types).take(MOST) {
                    rows.push(vec![text(self.say_name(&format!("{of}{}", f.name))), text(self.say_name(&f.kind)), text(if f.needed { "yes" } else { "" }), text(self.say(&f.about))]);
                }
                if rows.len() > 1 {
                    body.push(Piece::Table(rows));
                }
            }
            sections.push(Section { level: 2, title: self.name(Kind::Channel, &id), about: Some((Kind::Channel, id)), body });
        }
        let all = self.those(Kind::Document);
        if !all.is_empty() {
            sections.push(chapter("Documents"));
        }
        for id in all {
            let d = &m.documents[&id];
            let mut facts = vec![];
            if !d.tags.is_empty() {
                facts.push(("Tags", text(self.known(Kind::Tag, &d.tags))));
            }
            for (title, kind, l) in [("Objects", Kind::Object, &d.objects), ("Diagrams", Kind::Diagram, &d.diagrams)] {
                if !l.is_empty() {
                    facts.push((title, self.all(kind, l)));
                }
            }
            let told: Vec<Id> = d.decisions.iter().filter(|i| self.here.contains(&(Kind::Decision, i.to_string()))).cloned().collect();
            if !told.is_empty() {
                facts.push(("Decisions", self.all(Kind::Decision, &told)));
            }
            if !d.attachments.is_empty() {
                let names: Vec<String> = d.attachments.values().map(|a| format!("{} ({})", self.say(&a.name), documents::size_text(a.size))).collect();
                facts.push(("Attached, but not in here", text(names.join(", "))));
            }
            let mut body = vec![];
            if !facts.is_empty() {
                body.push(Piece::Facts(facts));
            }
            body.extend(self.written(&d.text));
            sections.push(Section { level: 2, title: self.name(Kind::Document, &id), about: Some((Kind::Document, id)), body });
        }
    }

    /// A name from a contract, where what looks like a path is one of the interface.
    fn say_name(&self, s: &str) -> String {
        if self.redact { super::exchange::redacted_source(s) } else { s.into() }
    }
}
