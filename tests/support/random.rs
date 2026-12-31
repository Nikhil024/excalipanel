//! Things that somebody could do to a model, made up but the same each time.

use excalidraw_rs::architecture::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

fn patch(kind: Kind, id: &str, v: serde_json::Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

fn delete(kind: Kind, id: &str) -> Command {
    Command::Delete { kind, id: id.into() }
}

fn new_object(m: &Model, id: &str, name: &str, kind: ObjectKind, parent: &str) -> Command {
    let domain = m.objects[parent].domain.clone();
    Command::Put { record: Record::Object(Arc::new(Object { id: id.into(), name: name.into(), kind, parent: Some(parent.into()), domain, ..Default::default() })) }
}

pub fn drawn(id: &str, x: f64) -> serde_json::Value {
    json!({ "id": id, "type": "rectangle", "x": x, "y": 0, "width": 50, "height": 50 })
}

/// Numbers that are the same each time.
pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
    pub fn any<'a, T>(&mut self, all: &'a BTreeMap<Id, T>) -> Option<&'a T> {
        let n = self.roll(all.len());
        all.values().nth(n)
    }
}

/// Something that could be done to a model, or not.
pub fn anything(m: &Model, dice: &mut Dice, mark: &str) -> Option<Command> {
    let n = dice.roll(1000);
    let object = |d: &mut Dice| d.any(&m.objects).filter(|o| o.kind != ObjectKind::Root).cloned();
    Some(match dice.roll(19) {
        0 => patch(Kind::Object, &object(dice)?.id, json!({ "name": format!("Name {}", n % 7) })),
        1 => patch(Kind::Object, &object(dice)?.id, json!({ "caption": format!("{mark}{n}") })),
        2 | 3 => delete(Kind::Object, &object(dice)?.id),
        4 => {
            let p = object(dice)?;
            let kind = [ObjectKind::App, ObjectKind::Store, ObjectKind::Component, ObjectKind::System][n % 4];
            let parent = if kind == ObjectKind::System { m.domains.values().next()?.root.clone() } else { p.id.clone() };
            // names meet now and then
            new_object(m, &format!("{mark}-{n}"), &format!("New {}", n % 5), kind, &parent)
        }
        5 => {
            let c = Connection { id: format!("{mark}-c{n}"), name: format!("Asks {n}"), from: object(dice)?.id.clone(), to: object(dice)?.id.clone(), ..Default::default() };
            Command::Put { record: Record::Connection(Arc::new(c)) }
        }
        6 => delete(Kind::Connection, &dice.any(&m.connections)?.id),
        7 => {
            let (d, o) = (dice.any(&m.diagrams)?, object(dice)?);
            let p = Placement { id: format!("{mark}-p{n}"), object: o.id.clone(), x: n as f64, y: 5.0, width: 200.0, height: 100.0, ..Default::default() };
            Command::Place { diagram: d.id.clone(), placement: p }
        }
        8 => {
            let d = dice.any(&m.diagrams)?;
            Command::Unplace { diagram: d.id.clone(), placement: dice.any(&d.placements)?.id.clone() }
        }
        9 => {
            let d = dice.any(&m.diagrams)?;
            patch(Kind::Diagram, &d.id, json!({ "placements": { dice.any(&d.placements)?.id.clone(): { "x": n } } }))
        }
        10 => patch(Kind::Object, &object(dice)?.id, json!({ "tags": [dice.any(&m.tags)?.id] })),
        11 => delete(Kind::Tag, &dice.any(&m.tags)?.id),
        12 => delete(Kind::Diagram, &dice.any(&m.diagrams)?.id),
        13 => {
            let c = dice.any(&m.connections)?;
            patch(Kind::Connection, &c.id, json!({ "to": object(dice)?.id }))
        }
        // where something is in the code, and which repositories there are
        15 => {
            let r = format!("repository{}", n % 3);
            let v = if n.is_multiple_of(5) && m.landscape.code.repositories.contains_key(&r) { json!(null) } else { json!({ "name": format!("Code {}{}", n % 3, if n.is_multiple_of(2) { " and more" } else { "" }), "url": format!("https://github.com/example/code{}", n % 3) }) };
            patch(Kind::Landscape, &m.landscape.id, json!({ "code": { "repositories": { r: v } } }))
        }
        16 => {
            let r = m.landscape.code.repositories.keys().nth(n % 3)?.clone();
            let o = dice.any(&m.objects).filter(|o| code::has_places(o.kind))?;
            let line = n.is_multiple_of(4).then_some(n + 1);
            patch(Kind::Object, &o.id, json!({ "places": if n.is_multiple_of(6) { json!(null) } else { json!([{ "repository": r, "path": format!("src/{}", n % 9), "line": line }]) } }))
        }
        // what's to be so, and what's left as it is
        17 => {
            let r = format!("rule{}", n % 5);
            let there = m.landscape.rules.contains_key(&r);
            let v = match n % 4 {
                0 if there => json!(null),
                1 if there => json!({ "except": { object(dice)?.id.clone(): { "reason": format!("{mark}{n}"), "time": n } } }),
                2 if there => json!({ "off": n % 8 == 2, "why": format!("{mark}{n}") }),
                _ => {
                    let checks = [
                        json!({ "kind": "has", "of": { "kinds": ["app"] }, "needs": ["owner", "caption"] }), json!({ "kind": "uses", "from": { "objects": [object(dice)?.id] }, "to": { "kinds": ["store"] } }),
                        json!({ "kind": "tagged", "of": { "kinds": ["system"] }, "tags": [dice.any(&m.tags)?.id] }), json!({ "kind": "text", "files": "**/*.rs", "never": format!("to{n}") }),
                    ];
                    // each of its own name, as nothing else tells them apart by hand
                    json!({ "name": format!("Rule {}", n % 5), "severity": (["high", "medium", "low"][n % 3]), "check": checks[n / 4 % 4], "order": (n % 5) as f64 })
                }
            };
            patch(Kind::Landscape, &m.landscape.id, json!({ "rules": { r: v } }))
        }
        18 => patch(Kind::Landscape, &m.landscape.id, json!({ "code": { "days": { format!("2026-01-{:02}", n % 28 + 1): { "found": n % 50, "counted": 50 } }, "passed": { format!("repository{}:src/{}", n % 3, n % 9): { "reason": format!("{mark}{n}") } } } })),
        _ => {
            let e: Vec<_> = (0..3).map(|i| drawn(&format!("r{}", (i + n) % 4), (n % 3) as f64)).collect();
            patch(Kind::Diagram, &dice.any(&m.diagrams)?.id, json!({ "drawing": e[..n % 4 % 3], "under": e[n % 4 % 3..] }))
        }
    })
}
