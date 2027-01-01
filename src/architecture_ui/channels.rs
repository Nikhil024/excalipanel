//! The page with the channels that messages go through: a table, a small picture of who puts them in and who takes them out, and those
//! that the model has already without calling them channels.

use super::inspector::{head, pick};
use super::objects::{at_right, count_line, looker, narrow, nothing_here, square};
use super::table::{Col, Pressed, Table, cell, ground};
use super::written::shown_name;
use super::{App, KnowledgeDialog, kind_icon};
use crate::app::Dialog;
use crate::architecture::channels::{Told, taken, told};
use crate::architecture::inventory::Column;
use crate::architecture::{Broker, Channel, Command, Id, Kind, MessageFormat, Model, Record, contracts, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::ui::{accent, bad, first_button};
use egui::{Align2, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::Arc;

pub(super) const CHANNEL: &str = "M5 6 C3.4 6 2.5 8 2.5 10 C2.5 12 3.4 14 5 14 L15 14 C16.6 14 17.5 12 17.5 10 C17.5 8 16.6 6 15 6 Z M5 6 C6.6 6 7.5 8 7.5 10 C7.5 12 6.6 14 5 14";

/// Those with somebody missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lacks {
    Producers,
    Consumers,
}

type Read = Arc<Result<contracts::Outline, contracts::Trouble>>;

#[derive(Default)]
pub struct ChannelsPage {
    pub search: String,
    pub broker: Option<Broker>,
    pub lacks: Option<Lacks>,
    pub table: Table,
    read: Option<(MessageFormat, String, Read)>,
}

/// Channels that were found in the model, before they're taken over.
pub struct Finding {
    pub all: Vec<Told>,
    pub ticked: BTreeSet<Id>,
}

impl App {
    pub fn new_channel(&mut self, by: Option<Id>) {
        let c = Channel { id: new_id(), name: t("arch.untitled_channel", "Untitled channel").into(), broker: Broker::default(), producers: by.into_iter().collect(), ..Default::default() };
        let id = c.id.clone();
        if self.carry_out(&format!("Add {}", c.name), vec![Command::Put { record: Record::Channel(Arc::new(c)) }]) {
            self.show_written(Kind::Channel, &id);
        }
    }

    /// Looks for channels that the model has already. Nothing is made before somebody says so.
    pub fn find_channels(&mut self) {
        self.settle();
        let Some(s) = self.session() else { return };
        let all: Vec<Told> = told(s.model(), &mut new_id).into_iter().filter(Told::is_new).collect();
        let ticked = all.iter().map(|t| t.channel.id.clone()).collect();
        self.dialog = Some(Dialog::Architecture(super::ArchitectureDialog::Knowledge(KnowledgeDialog::Channels(Finding { all, ticked }))));
    }

    /// Returns whether it stays open.
    pub(super) fn channels_dialog(&mut self, ui: &mut Ui, f: &mut Finding) -> bool {
        ui.set_width(520.0);
        ui.heading(t("arch.channels_in_model", "Channels that the model has already"));
        let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
        if f.all.is_empty() {
            crate::ui::wrapped(ui, t("arch.no_channels_in_model", "There are none that aren't here yet. It goes by stores that are a topic or a queue, by what publishes to, sends to and consumes from them, and by what goes through them."), |t| t.weak());
            ui.add_space(6.0);
            return !ui.button(t("buttons.close", "Close")).clicked();
        }
        crate::ui::wrapped(ui, t("arch.channels_in_model_about", "They come from stores that are a topic or a queue, and from their connections. Nothing in the model changes, and those you leave out can be taken later."), |t| t.size(12.5).weak());
        ui.add_space(4.0);
        egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
            for x in &f.all {
                let mut on = f.ticked.contains(&x.channel.id);
                let names = |l: &[Id]| if l.is_empty() { t("arch.nobody", "nobody").to_string() } else { l.iter().map(|o| m.name_of(Kind::Object, o)).collect::<Vec<_>>().join(", ") };
                let title = if x.known { fill("arch.channel_more", "{name}, which is there already, gets more", &[("name", &x.channel.name)]) } else { visual(&x.channel.name) };
                if ui.checkbox(&mut on, RichText::new(title).strong()).changed() {
                    if on { f.ticked.insert(x.channel.id.clone()) } else { f.ticked.remove(&x.channel.id) };
                }
                ui.indent(&x.channel.id, |ui| {
                    let v = [("from", names(&x.channel.producers)), ("to", names(&x.channel.consumers)), ("broker", x.channel.broker.name().to_string())];
                    let v: Vec<(&str, &str)> = v.iter().map(|(k, v)| (*k, v.as_str())).collect();
                    crate::ui::wrapped(ui, &fill("arch.channel_told", "{broker}. In: {from}. Out: {to}", &v), |t| t.size(12.5).weak());
                });
            }
        });
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            let n = f.ticked.len();
            let go = ui.add_enabled_ui(n > 0, |ui| first_button(ui, &fill("arch.add_n_channels", "Add {n}", &[("n", &n.to_string())]), vec2(110.0, 28.0)).clicked()).inner;
            if go {
                let all: Vec<Told> = f.all.iter().filter(|x| f.ticked.contains(&x.channel.id)).map(|x| x.as_of_now(&m)).collect();
                let c = taken(&all);
                keep = !self.carry_out(&format!("Add {n} channels from the model"), c);
                if !keep {
                    self.turn_to(super::Page::Channels);
                }
            }
            if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                keep = false;
            }
        });
        keep
    }

    pub(super) fn channels_page(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut self.architecture.channels.search, t("arch.search_channels", "Search channels..."));
            let all = Broker::ALL.iter().map(|b| (*b, b.name().to_string())).collect();
            narrow(ui, "f broker", t("arch.broker_filter", "Filter by broker"), &mut self.architecture.channels.broker, t("arch.any_broker", "Any broker"), all, 120.0);
            let lacks = vec![(Lacks::Producers, t("arch.without_producers", "Nobody puts in").to_string()), (Lacks::Consumers, t("arch.without_consumers", "Nobody takes out").to_string())];
            narrow(ui, "f lacks", t("arch.lacks_filter", "Filter by who is missing"), &mut self.architecture.channels.lacks, t("arch.whoever", "All of them"), lacks, 150.0);
            if !self.view {
                at_right(ui, 260.0, |ui| {
                    if first_button(ui, t("arch.new_channel", "New channel"), vec2(110.0, 28.0)).clicked() {
                        self.new_channel(None);
                    }
                    if ui.add(egui::Button::new(t("arch.channels_from_model", "From the model…")).min_size(vec2(130.0, 28.0))).clicked() {
                        self.find_channels();
                    }
                });
            }
        });
        ui.add_space(4.0);
        // the picture needs more room than facts do
        let all = ui.available_width();
        self.list_and_page(ui, (all - 360.0).max(all * 0.4), Self::channel_table, |a, ui| {
            egui::ScrollArea::vertical().id_salt("about channel").auto_shrink(false).show(ui, |ui| {
                ui.set_width(ui.available_width() - 12.0);
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                a.about_channel(ui);
            });
        });
    }

    fn channel_table(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let p = &self.architecture.channels;
        let wanted = plain_name(&p.search);
        let words: Vec<&str> = wanted.split_whitespace().collect();
        let names = |l: &[Id]| l.iter().map(|o| m.name_of(Kind::Object, o)).collect::<Vec<_>>().join(", ");
        let present = |l: &[Id]| crate::architecture::channels::present(&m, l).next().is_some();
        let mut rows: Vec<(Arc<Channel>, String, String)> = m.channels.values().filter(|c| p.broker.is_none_or(|b| b == c.broker)).filter(|c| match p.lacks {
            None => true,
            Some(Lacks::Producers) => !present(&c.producers),
            Some(Lacks::Consumers) => !present(&c.consumers),
        }).filter_map(|c| {
            let (from, to) = (names(&c.producers), names(&c.consumers));
            let text = plain_name(&format!("{} {} {} {from} {to} {}", c.name, c.topic, c.broker.name(), c.description));
            words.iter().all(|w| text.contains(w)).then(|| (c.clone(), from, to))
        }).collect();
        let mut table = std::mem::take(&mut self.architecture.channels.table);
        rows.sort_by_cached_key(|r| match table.sort.by {
            Column::Type => (r.0.broker.name().to_string(), plain_name(&r.0.name)),
            _ => (String::new(), plain_name(&r.0.name)),
        });
        if table.sort.down {
            rows.reverse();
        }
        count_line(ui, rows.len(), m.channels.len(), 0);
        let ids: Vec<Id> = rows.iter().map(|r| r.0.id.clone()).collect();
        table.chosen.keep(|id| m.channels.contains_key(id));
        if rows.is_empty() {
            let about = (t("arch.no_channels", "No channels yet"), t("arch.no_channels_about", "A channel is a topic or a queue with who puts messages in and who takes them out. Those that are in the model already can be taken from there."));
            if nothing_here(ui, m.channels.is_empty(), about) {
                self.architecture.channels = ChannelsPage::default();
                return;
            }
            self.architecture.channels.table = table;
            return;
        }
        if std::mem::take(&mut self.architecture.jump_to_chosen) {
            table.jump = table.chosen.one().and_then(|c| ids.iter().position(|i| i == c));
        }
        let pressed = if self.dialog.is_none() && self.architecture.writing.is_none() { table.keys(ui, &ids) } else { None };
        // it's only about one at a time
        if let Some(last) = table.chosen.ids.last().cloned().filter(|_| table.chosen.ids.len() > 1) {
            table.chosen.only(&last);
        }
        let cols = [
            Col { name: t("arch.name", "Name"), width: -1.6, sort: Some(Column::Name) },
            Col { name: t("arch.broker", "Broker"), width: 96.0, sort: Some(Column::Type) },
            Col { name: t("arch.puts_in", "Puts in"), width: -1.5, sort: None },
            Col { name: t("arch.takes_out", "Takes out"), width: -1.5, sort: None },
        ];
        let mut chosen = std::mem::take(&mut table.chosen);
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let (c, from, to) = &rows[i];
            let resp = ground(ui, r, &c.id, &fill("arch.channel_row", "{name}, channel", &[("name", &c.name)]), chosen.has(&c.id));
            let v = ui.visuals();
            let (ink, weak, warn) = (v.text_color(), v.weak_text_color(), bad(ui));
            icons::paint(ui.painter(), square(cells[0].left() + 8.0, r, 16.0), CHANNEL, accent(v.dark_mode), 1.2);
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 24.0), &visual(&c.name), ink, 13.5);
            cell(ui.painter(), cells[1], c.broker.name(), weak, 12.5);
            for (at, names) in [(cells[2], from), (cells[3], to)] {
                if names.is_empty() { cell(ui.painter(), at, t("arch.nobody", "nobody"), warn, 12.5) } else { cell(ui.painter(), at, &visual(names), ink.gamma_multiply(0.85), 12.5) };
            }
            if resp.clicked() {
                chosen.only(&c.id);
            }
        });
        let now = chosen.one().cloned();
        table.chosen = chosen;
        self.architecture.channels.table = table;
        if let (Some(Pressed::Delete), Some(id)) = (pressed, now)
            && !self.view
        {
            self.ask_delete(Kind::Channel, &id);
        }
    }

    fn about_channel(&mut self, ui: &mut Ui) {
        let one = self.architecture.channels.table.chosen.one().cloned();
        let Some(c) = one.and_then(|c| self.session()?.model().channels.get(&c).cloned()) else {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.choose_channel", "Click a channel to see what goes through it.")).weak());
            return;
        };
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        if let Some(o) = channel_picture(ui, &m, &c) {
            self.go_to_record(Kind::Object, &o);
            return;
        }
        let of = (Kind::Channel, c.id.as_str());
        if self.view {
            ui.label(RichText::new(visual(&c.name)).size(17.0));
            ui.label(RichText::new(visual(&[c.broker.name(), &c.topic].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("  ·  "))).weak());
            let blocks = self.read_text(&c.description);
            if let Some(l) = super::docs::show_blocks(ui, &blocks) {
                self.follow_link(&l);
            }
            ui.spacing_mut().item_spacing.y = 4.0;
        } else {
            self.text_field(ui, of, "name", &c.name, t("arch.name", "Name"), 1);
            ui.columns(2, |l| {
                head(&mut l[0], t("arch.broker", "Broker"));
                let all: Vec<(Broker, String)> = Broker::ALL.iter().map(|b| (*b, b.name().to_string())).collect();
                if let Some(b) = pick(&mut l[0], "broker", t("arch.broker", "Broker"), &c.broker, &all) {
                    self.patch(&format!("Change the broker of {}", c.name), Kind::Channel, &c.id, json!({ "broker": b }));
                }
                self.text_field(&mut l[1], of, "topic", &c.topic, t("arch.topic", "Topic or queue"), 1);
            });
            self.text_field(ui, of, "description", &c.description, t("arch.description", "Description"), 2);
        }
        self.linked(ui, of, "producers", Kind::Object, &c.producers, t("arch.who_puts_in", "Who puts messages in"), t("arch.add_producer", "Add who puts messages in"));
        self.linked(ui, of, "consumers", Kind::Object, &c.consumers, t("arch.who_takes_out", "Who takes them out"), t("arch.add_taker", "Add who takes them out"));
        self.channel_object(ui, &m, &c);
        self.channel_message(ui, &c);
        self.written_end(ui, Kind::Channel, &c.id, t("arch.delete_channel", "Delete channel"));
    }

    /// What stands for it on the diagrams.
    fn channel_object(&mut self, ui: &mut Ui, m: &Model, c: &Channel) {
        use super::inspector::{Picked, search_pick};
        if self.view && c.object.is_none() {
            return;
        }
        head(ui, t("arch.on_diagrams_as", "On diagrams as"));
        if self.view {
            let o = c.object.clone().unwrap_or_default();
            if Self::way(ui, m.objects.get(&o).map_or(icons::CLOSE, |o| kind_icon(o.kind)), &visual(&shown_name(m, Kind::Object, &o)), true) {
                self.go_to_record(Kind::Object, &o);
            }
            return;
        }
        let stores = || m.objects.values().filter(|o| o.kind == crate::architecture::ObjectKind::Store || c.object.as_ref() == Some(&o.id)).map(|o| (o.id.clone(), super::inspector::parent_name(m, o))).collect();
        let all = super::objects::all_or(ui, c.object.as_ref(), stores);
        let new = match search_pick(ui, "channel object", t("arch.on_diagrams_as", "On diagrams as"), c.object.as_ref(), t("arch.no_store", "No store"), all, false) {
            Some(Picked::One(o)) => json!(o),
            Some(Picked::Nothing) => json!(null),
            _ => return,
        };
        self.patch(&format!("Say what {} is on diagrams", c.name), Kind::Channel, &c.id, json!({ "object": new }));
    }

    /// What a message looks like.
    fn channel_message(&mut self, ui: &mut Ui, c: &Arc<Channel>) {
        if self.view && c.schema.trim().is_empty() {
            return;
        }
        head(ui, t("arch.message", "Message"));
        if !self.view {
            ui.horizontal(|ui| {
                ui.scope(|ui| {
                    ui.set_max_width(130.0);
                    let all: Vec<(MessageFormat, String)> = MessageFormat::ALL.iter().map(|f| (*f, f.name().to_string())).collect();
                    if let Some(f) = pick(ui, "message format", t("arch.message_format", "Format of the messages"), &c.format, &all) {
                        self.patch(&format!("Change the format of {}", c.name), Kind::Channel, &c.id, json!({ "format": f }));
                    }
                });
                if ui.button(t("arch.write_schema", "Write its schema…")).clicked() {
                    self.write_field(Kind::Channel, &c.id, "schema");
                }
            });
        }
        if c.schema.trim().is_empty() {
            return;
        }
        let known = self.architecture.channels.read.as_ref().filter(|r| r.0 == c.format && r.1 == c.schema).map(|r| r.2.clone());
        let read = known.unwrap_or_else(|| {
            let r = Arc::new(contracts::message(c.format, &c.schema));
            self.architecture.channels.read = Some((c.format, c.schema.clone(), r.clone()));
            r
        });
        match &*read {
            Ok(o) => {
                for f in o.groups.iter().flat_map(|g| &g.items).flat_map(|i| &i.parts) {
                    self.show_fields(ui, &contracts::Outline::default(), &f.fields);
                }
                for (name, ty) in o.types.iter().take(60) {
                    ui.label(RichText::new(visual(&format!("{name}  ({})", ty.sort))).size(13.0).strong());
                    self.show_fields(ui, &contracts::Outline::default(), &ty.fields);
                    if !ty.values.is_empty() {
                        crate::ui::wrapped(ui, &visual(&ty.values.iter().take(40).map(|v| v.name.as_str()).collect::<Vec<_>>().join(", ")), |t| t.size(12.0).weak());
                    }
                }
            }
            Err(e) => {
                if c.format != MessageFormat::Text {
                    ui.colored_label(bad(ui), super::contracts::told(&Err(e.clone())));
                }
                let start: String = c.schema.chars().take(3000).collect();
                egui::Frame::new().fill(ui.visuals().widgets.inactive.bg_fill).corner_radius(6).inner_margin(8).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(egui::Label::new(RichText::new(start).monospace().size(12.0)).wrap());
                });
            }
        }
    }
}

/// How many are drawn at each side. The lists below have all of them.
const MOST_DRAWN: usize = 6;

/// Who puts something in, the channel, and who takes it out. Gives the object that was clicked.
fn channel_picture(ui: &mut Ui, m: &Model, c: &Channel) -> Option<Id> {
    const BOX: f32 = 30.0;
    const GAP: f32 = 8.0;
    let rows = c.producers.len().max(c.consumers.len()).clamp(1, MOST_DRAWN + 1);
    let height = (rows as f32 * (BOX + GAP) + 26.0).max(92.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let v = ui.visuals().clone();
    ui.painter().rect_filled(r, 8.0, v.extreme_bg_color);
    let wide = ((r.width() - 76.0) / 2.0 - 34.0).clamp(60.0, 170.0);
    let mid = r.center();
    let pipe = Rect::from_center_size(mid, vec2(66.0, 40.0));
    let ink = accent(v.dark_mode);
    let mut clicked = None;
    for (l, left) in [(&c.producers, true), (&c.consumers, false)] {
        let shown = if l.len() > MOST_DRAWN + 1 { MOST_DRAWN } else { l.len() };
        let n = shown + usize::from(l.len() > shown);
        let top = mid.y - (n.max(1) as f32 * (BOX + GAP) - GAP) / 2.0;
        let x = if left { r.left() + 10.0 } else { r.right() - 10.0 - wide };
        let line = |y: f32, faint: bool| {
            let (a, b) = if left { (pos2(x + wide + 2.0, y), pos2(pipe.left() - 3.0, mid.y)) } else { (pos2(pipe.right() + 3.0, mid.y), pos2(x - 3.0, y)) };
            let s = Stroke::new(1.4, v.weak_text_color().gamma_multiply(if faint { 0.4 } else { 1.0 }));
            // it leaves and arrives level
            let bend = (b.x - a.x) * 0.5;
            let curve = egui::epaint::CubicBezierShape::from_points_stroke([a, a + vec2(bend, 0.0), b - vec2(bend, 0.0), b], false, egui::Color32::TRANSPARENT, s);
            ui.painter().add(curve);
            if !faint {
                ui.painter().add(egui::Shape::line(vec![b + vec2(-5.0, -3.5), b, b + vec2(-5.0, 3.5)], s));
            }
        };
        if l.is_empty() {
            let at = Rect::from_min_size(pos2(x, top), vec2(wide, BOX));
            let mut dash = vec![];
            for [a, b] in [[at.left_top(), at.right_top()], [at.right_top(), at.right_bottom()], [at.right_bottom(), at.left_bottom()], [at.left_bottom(), at.left_top()]] {
                dash.extend(egui::Shape::dashed_line(&[a, b], Stroke::new(1.0, bad(ui)), 4.0, 3.0));
            }
            ui.painter().extend(dash);
            ui.painter().text(at.center(), Align2::CENTER_CENTER, t("arch.nobody", "nobody"), FontId::proportional(12.0), bad(ui));
            line(at.center().y, true);
            continue;
        }
        for (i, id) in l.iter().take(shown).enumerate() {
            let at = Rect::from_min_size(pos2(x, top + i as f32 * (BOX + GAP)), vec2(wide, BOX));
            let name = m.name_of(Kind::Object, id);
            let resp = ui.interact(at, ui.scope_id().with(("end", left, i)), Sense::click());
            let what = if left { t("arch.puts_in", "Puts in") } else { t("arch.takes_out", "Takes out") };
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{what}: {name}")));
            let on = resp.hovered() || resp.has_focus();
            ui.painter().rect(at, 5.0, if on { v.widgets.inactive.bg_fill } else { v.panel_fill }, Stroke::new(1.2, if on { ink } else { v.weak_text_color() }), StrokeKind::Inside);
            let icon = m.objects.get(id).map_or(icons::CLOSE, |o| kind_icon(o.kind));
            icons::paint(ui.painter(), square(at.left() + 13.0, at, 13.0), icon, v.text_color(), 1.1);
            cell(ui.painter(), at.with_min_x(at.left() + 24.0).with_max_x(at.right() - 5.0), &visual(&name), v.text_color(), 12.0);
            line(at.center().y, false);
            if resp.on_hover_text(visual(&m.path_of(id))).clicked() {
                clicked = Some(id.clone());
            }
        }
        if l.len() > shown {
            let y = top + shown as f32 * (BOX + GAP) + BOX / 2.0;
            ui.painter().text(pos2(x + wide / 2.0, y), Align2::CENTER_CENTER, fill("arch.and_n_more", "and {n} more", &[("n", &(l.len() - shown).to_string())]), FontId::proportional(12.0), v.weak_text_color());
        }
    }
    // the pipe that all of it goes through
    let cap = 9.0;
    let body = Rect::from_min_max(pos2(pipe.left() + cap, pipe.top()), pos2(pipe.right() - cap, pipe.bottom()));
    let fill_color = ink.gamma_multiply(0.16);
    let s = Stroke::new(1.5, ink);
    ui.painter().add(egui::epaint::EllipseShape { center: pos2(body.right(), mid.y), radius: vec2(cap, pipe.height() / 2.0), fill: fill_color, stroke: s, angle: 0.0 });
    ui.painter().rect_filled(body, 0.0, v.extreme_bg_color);
    ui.painter().rect_filled(body, 0.0, fill_color);
    ui.painter().hline(body.x_range(), pipe.top(), s);
    ui.painter().hline(body.x_range(), pipe.bottom(), s);
    ui.painter().add(egui::epaint::EllipseShape { center: pos2(body.left(), mid.y), radius: vec2(cap, pipe.height() / 2.0), fill: v.extreme_bg_color, stroke: s, angle: 0.0 });
    let short = if c.topic.is_empty() { c.broker.name() } else { &c.topic };
    let job = {
        let mut j = egui::text::LayoutJob::simple_singleline(visual(short), FontId::proportional(11.0), v.weak_text_color());
        j.wrap = egui::text::TextWrapping::truncate_at_width(r.width() - 2.0 * wide - 40.0);
        j
    };
    let g = ui.painter().layout_job(job);
    ui.painter().galley(pos2(mid.x - g.size().x / 2.0, pipe.bottom() + 5.0), g, v.weak_text_color());
    ui.add_space(4.0);
    clicked
}
