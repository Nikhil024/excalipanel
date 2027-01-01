//! Channels that can be told from what a model has already: stores that are topics or queues, and what's connected with them. They're
//! only made when somebody asks for that, and are shown before.

use super::{Broker, Channel, Command, Connection, Direction, Id, Kind, Model, Object, ObjectKind, Record, Relation, Status, Subtype, likely, plain_name};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A channel that's there in the model without being called one.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    /// The channel as it would be. If there's one for the same store already it has its id, and everything that it says itself.
    pub channel: Channel,
    pub known: bool,
    /// How many of those that put something in, and take something out, are new.
    pub new_producers: usize,
    pub new_consumers: usize,
    /// The connections that say so.
    pub by: Vec<Id>,
}

impl Told {
    /// Whether taking it over would change anything.
    pub fn is_new(&self) -> bool {
        !self.known || self.new_producers + self.new_consumers > 0
    }

    /// The same if the channel was changed since: what's new comes to those that it has by now.
    pub fn as_of_now(&self, m: &Model) -> Told {
        let mut t = self.clone();
        if let Some(c) = m.channels.get(&t.channel.id).filter(|_| t.known) {
            let with = |now: &[Id], all: &[Id], new: usize| now.iter().chain(all[all.len() - new..].iter().filter(|x| !now.contains(x))).cloned().collect::<Vec<_>>();
            let (producers, consumers) = (with(&c.producers, &t.channel.producers, t.new_producers), with(&c.consumers, &t.channel.consumers, t.new_consumers));
            t.channel = Channel { producers, consumers, ..Channel::clone(c) };
        }
        t
    }
}

fn passes_on(o: &Object) -> bool {
    o.kind == ObjectKind::Store && matches!(o.subtype, Some(Subtype::Topic | Subtype::Queue)) && o.status != Status::Removed
}

/// What carries it, as far as its technologies or its name say so.
pub fn broker_of(m: &Model, o: &Object) -> Broker {
    let words = [("kafka", Broker::Kafka), ("redpanda", Broker::Kafka), ("nats", Broker::Nats), ("jetstream", Broker::Nats), ("rabbit", Broker::Rabbitmq), ("sqs", Broker::Sqs), ("simple queue", Broker::Sqs), ("redis", Broker::Redis), ("valkey", Broker::Redis), ("pulsar", Broker::Pulsar)];
    let of = |s: &str| {
        let s = plain_name(s);
        words.iter().find(|w| s.split(|c: char| !c.is_alphanumeric()).any(|p| p.starts_with(w.0)) || w.0.contains(' ') && s.contains(w.0)).map(|w| w.1)
    };
    let of_parent = || o.parent.as_ref().and_then(|p| m.objects.get(p)).and_then(|p| of(&p.name));
    o.technologies.iter().filter_map(|t| m.technologies.get(t)).find_map(|t| of(&t.name)).or_else(|| of(&o.name)).or_else(of_parent).unwrap_or_default()
}

/// Whether one of the two puts something in or takes something out, by the end that isn't the store.
fn parts(m: &Model, c: &Connection, store: &str) -> (bool, bool) {
    let away = c.from == store;
    match c.relation.or_else(|| likely(m, c)) {
        // the kind says what the one that it starts from does
        Some(Relation::PublishesTo | Relation::SendsTo | Relation::WritesTo) if !away => (true, false),
        Some(Relation::ConsumesFrom | Relation::ReceivesFrom | Relation::ReadsFrom) if !away => (false, true),
        Some(Relation::ReadsAndWrites) => (true, true),
        // what's sent from the store goes to whoever is at the other end
        Some(Relation::PublishesTo | Relation::SendsTo) | None if away => (false, true),
        _ if c.direction == Direction::Both => (true, true),
        _ if c.direction == Direction::None => (false, false),
        _ if away => (false, true),
        _ => (true, false),
    }
}

/// All channels that the model has in it, in the order of their names.
pub fn told(m: &Model, new_id: &mut dyn FnMut() -> Id) -> Vec<Told> {
    /// Who puts in, who takes out, and the connections that say so.
    type Ends = (Vec<Id>, Vec<Id>, Vec<Id>);
    let mut found: BTreeMap<&Id, Ends> = m.objects.values().filter(|o| passes_on(o)).map(|o| (&o.id, Default::default())).collect();
    let put = |l: &mut Vec<Id>, id: &Id| {
        if !l.contains(id) {
            l.push(id.clone());
        }
    };
    let stays = |id: &Id| m.objects.get(id).is_some_and(|o| o.status != Status::Removed);
    for c in m.connections.values().filter(|c| c.status != Status::Removed && stays(&c.from) && stays(&c.to)) {
        for (store, other) in [(&c.to, &c.from), (&c.from, &c.to)] {
            let Some((producers, consumers, by)) = found.get_mut(store) else { continue };
            let (puts, takes) = parts(m, c, store);
            if puts {
                put(producers, other);
            }
            if takes {
                put(consumers, other);
            }
            if puts || takes {
                put(by, &c.id);
            }
        }
        // what goes through it is put in at one end and taken out at the other
        if let Some((producers, consumers, by)) = c.via.as_ref().and_then(|v| found.get_mut(v)) {
            let back = matches!(c.relation, Some(Relation::ConsumesFrom | Relation::ReceivesFrom));
            let (from, to) = if back { (&c.to, &c.from) } else { (&c.from, &c.to) };
            put(producers, from);
            put(consumers, to);
            if c.direction == Direction::Both {
                put(producers, to);
                put(consumers, from);
            }
            put(by, &c.id);
        }
    }
    let mut out: Vec<Told> = found.into_iter().map(|(id, (producers, consumers, by))| {
        let o: &Arc<Object> = &m.objects[id];
        let known = m.channels.values().find(|c| c.object.as_ref() == Some(id));
        let mut c = known.map_or_else(
            || Channel { id: new_id(), name: o.name.clone(), broker: broker_of(m, o), topic: o.name.clone(), object: Some(id.clone()), ..Default::default() },
            |c| Channel::clone(c),
        );
        let (p, q) = (c.producers.len(), c.consumers.len());
        producers.iter().for_each(|x| put(&mut c.producers, x));
        consumers.iter().for_each(|x| put(&mut c.consumers, x));
        Told { known: known.is_some(), new_producers: c.producers.len() - p, new_consumers: c.consumers.len() - q, by, channel: c }
    }).collect();
    out.sort_by_cached_key(|t| (plain_name(&t.channel.name), t.channel.id.clone()));
    out
}

/// What takes them over.
pub fn taken<'a>(all: impl IntoIterator<Item = &'a Told>) -> Vec<Command> {
    all.into_iter().filter(|t| t.is_new()).map(|t| match t.known {
        false => Command::Put { record: Record::Channel(Arc::new(t.channel.clone())) },
        true => {
            let f = json!({ "producers": t.channel.producers, "consumers": t.channel.consumers });
            Command::Patch { kind: Kind::Channel, id: t.channel.id.clone(), fields: f.as_object().cloned().unwrap_or_default() }
        }
    }).collect()
}

/// Those of a list that aren't marked as removed.
pub fn present<'a>(m: &'a Model, l: &'a [Id]) -> impl Iterator<Item = &'a Arc<Object>> {
    l.iter().filter_map(|id| m.objects.get(id)).filter(|o| o.status != Status::Removed)
}
