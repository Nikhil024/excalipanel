//! What kind of a connection something is, where it's looked at and changed.

use super::fields;
use super::inspector::{STATUSES, head, pick, status_word};
use super::objects::tint;
use crate::app::App;
use crate::architecture::inventory::Want;
use crate::architecture::{Command, Connection, Id, Kind, Relation, likely};
use crate::lang::{fill, t};
use egui::{RichText, Ui, vec2};
use serde_json::json;
use std::collections::BTreeMap;

pub(crate) fn relation_word(r: Relation) -> &'static str {
    match r {
        Relation::Uses => t("arch.uses", "Uses"),
        Relation::Calls => t("arch.calls", "Calls"),
        Relation::ReadsFrom => t("arch.reads_from", "Reads from"),
        Relation::WritesTo => t("arch.writes_to", "Writes to"),
        Relation::ReadsAndWrites => t("arch.reads_and_writes", "Reads and writes"),
        Relation::SendsTo => t("arch.sends_to", "Sends to"),
        Relation::ReceivesFrom => t("arch.receives_from", "Receives from"),
        Relation::PublishesTo => t("arch.publishes_to", "Publishes to"),
        Relation::ConsumesFrom => t("arch.consumes_from", "Consumes from"),
        Relation::DependsOn => t("arch.depends_on", "Depends on"),
        Relation::Implements => t("arch.implements", "Implements"),
        Relation::Extends => t("arch.extends", "Extends"),
    }
}

/// The kinds to choose from, with what the first of them says.
fn all(first: &str) -> Vec<(Option<Relation>, String)> {
    let some = Relation::ALL.iter().map(|r| (Some(*r), relation_word(*r).to_string()));
    std::iter::once((None, first.to_string())).chain(some).collect()
}

fn offer(ui: &mut Ui, label: String) -> bool {
    ui.add(egui::Button::new(RichText::new(label).size(12.5)).min_size(vec2(ui.available_width(), 24.0))).clicked()
}

impl App {
    /// What kind of a connection it is, next to its status. What it looks like is offered, and never set by itself.
    pub(super) fn relation_and_status(&mut self, ui: &mut Ui, c: &Connection) {
        let (title, state) = (t("arch.relation", "Kind of connection"), t("arch.status", "Status"));
        let (mut wanted, status) = ui.columns(2, |ui| {
            head(&mut ui[0], title);
            head(&mut ui[1], state);
            let kind = pick(&mut ui[0], "relation", title, &c.relation, &all(t("arch.not_said", "Not said")));
            (kind, pick(&mut ui[1], "status", state, &c.status, &STATUSES.map(|s| (s, status_word(s).to_string()))))
        });
        if let Some(v) = status {
            self.patch("Change status of a connection", Kind::Connection, &c.id, json!({ "status": v }));
        }
        let looks = self.session().and_then(|s| likely(s.model(), c));
        if let Some(r) = looks
            && offer(ui, fill("arch.looks_like", "Looks like: {kind}. Set it", &[("kind", relation_word(r))]))
        {
            wanted = Some(Some(r));
        }
        if let Some(r) = wanted {
            self.patch("Change kind of a connection", Kind::Connection, &c.id, json!({ "relation": r }));
        }
    }

    /// The same for several, where all that nobody said can be taken as it's offered.
    pub(super) fn relation_of_many(&mut self, ui: &mut Ui, ids: &[Id]) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let there: Vec<_> = ids.iter().filter_map(|c| m.connections.get(c)).collect();
        let Some(first) = there.first().map(|c| c.relation) else { return };
        let same = there.iter().all(|c| c.relation == first);
        let offered: BTreeMap<Id, Relation> = there.iter().filter_map(|c| Some((c.id.clone(), likely(m, c)?))).collect();
        let title = t("arch.relation", "Kind of connection");
        head(ui, title);
        // nothing is chosen where they differ
        let mut list = all(t("arch.not_said", "Not said")).into_iter().map(|(r, s)| (Some(r), s)).collect::<Vec<_>>();
        if !same {
            list.insert(0, (None, t("arch.mixed", "Mixed").into()));
        }
        let patch = |id: &Id, r: Option<Relation>| Command::Patch { kind: Kind::Connection, id: id.clone(), fields: fields(json!({ "relation": r })) };
        let mut c: Vec<Command> = vec![];
        if let Some(Some(r)) = pick(ui, "relation", title, &same.then_some(first), &list) {
            c = ids.iter().map(|id| patch(id, r)).collect();
        }
        if !offered.is_empty() {
            let label = fill("arch.take_likely", "Set what it looks like for {count} without one", &[("count", &offered.len().to_string())]);
            if offer(ui, label) {
                c = offered.iter().map(|(id, r)| patch(id, Some(*r))).collect();
            }
        }
        if !c.is_empty() {
            self.carry_out("Change kind of connections", c);
        }
    }

    /// Filters the table by the kinds that there are.
    pub(super) fn relation_filter(&self, ui: &mut Ui, want: &mut Want) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let is = |r: Relation| Want::One(r.id().into());
        let there: std::collections::BTreeSet<Relation> = m.connections.values().filter_map(|c| c.relation).collect();
        if there.is_empty() && *want == Want::Any {
            return;
        }
        let mut list = vec![(Want::Any, t("arch.any_relation", "Any kind").to_string()), (Want::None, t("arch.no_relation", "No kind").to_string())];
        list.extend(Relation::ALL.iter().filter(|r| there.contains(r) || *want == is(**r)).map(|r| (is(*r), relation_word(*r).to_string())));
        ui.allocate_ui(vec2(128.0, 24.0), |ui| {
            if *want != Want::Any {
                tint(ui);
            }
            if let Some(w) = pick(ui, "f relation", t("arch.relation_filter", "Filter by kind of connection"), want, &list) {
                *want = w;
            }
        });
    }
}
