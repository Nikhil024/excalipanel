//! The page that shows who owns what: a circle for each team, as large as what it owns, with lines for what connects them. How much has an
//! owner at all is at the side, and the same is there as a table.

use super::inspector::{connection_name, head};
use super::knowledge::shade;
use super::objects::{count_line, looker, nothing_here};
use super::table::{Col, Table, cell, ground};
use super::{Page, kind_icon};
use crate::app::App;
use crate::architecture::inventory::{Column, Filter, Want};
use crate::architecture::ownership::{self, Map, Owned, Share, Tier};
use crate::architecture::{Graph, Id, Kind, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, icon_button, wrapped};
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use std::sync::Arc;

pub(super) const OWNERS: &str = "O6.5 7 4 4 O14.5 13 3.2 3.2 O14.5 4 1.8 1.8 M9.5 9.8 L12 11.2 M10.4 6 L12.7 4.8";

/// What's looked at more closely.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum About {
    /// Nothing is for what nobody owns.
    Team(Option<Id>),
    Between(Option<Id>, Option<Id>),
}

pub struct OwnershipPage {
    pub as_table: bool,
    /// Whether what's in something owned counts as well.
    pub inside: bool,
    pub unowned: bool,
    pub search: String,
    pub chosen: Option<About>,
    table: Table,
    made: Option<Made>,
}

/// The map, and of what, for which domain and whether with what's inside that was.
type Made = (Arc<Graph>, Option<Id>, bool, Arc<Map>);

impl Default for OwnershipPage {
    fn default() -> Self {
        OwnershipPage { as_table: false, inside: false, unowned: true, search: String::new(), chosen: None, table: Table::default(), made: None }
    }
}

const NOBODY: Color32 = Color32::from_rgb(0x86, 0x8e, 0x96);

fn color_of(o: &Owned, dark: bool) -> Color32 {
    if o.team.is_none() { NOBODY } else { shade(&o.color, dark) }
}

fn name_of(o: &Owned) -> String {
    if o.team.is_none() { t("arch.nobody", "Nobody").into() } else { o.name.clone() }
}

fn tier_word(t_: Tier) -> &'static str {
    match t_ {
        Tier::Systems => t("arch.systems", "Systems"),
        Tier::Apps => t("arch.apps_and_stores", "Apps and stores"),
        Tier::Components => t("arch.components", "Components"),
    }
}

impl App {
    pub fn owners_map(&mut self) -> Arc<Map> {
        let (domain, inside) = (self.chosen_domain(), self.architecture.ownership.inside);
        let Some(s) = self.session() else { return Default::default() };
        let g = s.graph().clone();
        if let Some((of, d, i, m)) = &self.architecture.ownership.made
            && Arc::ptr_eq(of, &g) && *d == domain && *i == inside
        {
            return m.clone();
        }
        let map = Arc::new(ownership::map(s.model(), domain.as_ref(), inside));
        self.architecture.ownership.made = Some((g, domain, inside, map.clone()));
        map
    }

    pub(super) fn ownership_page(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            let o = &mut self.architecture.ownership;
            ui.selectable_value(&mut o.as_table, false, t("arch.as_map", "Map"));
            ui.selectable_value(&mut o.as_table, true, t("arch.as_table", "Table"));
            looker(ui, &mut o.search, t("arch.search_teams", "Search teams..."));
            self.domain_pick(ui, "domain of the page");
            let o = &mut self.architecture.ownership;
            ui.checkbox(&mut o.inside, t("arch.owned_inside", "With what's inside of what's owned"));
            ui.checkbox(&mut o.unowned, t("arch.show_unowned", "What nobody owns"));
        });
        ui.add_space(4.0);
        let map = self.owners_map();
        let there = |x: &Option<Id>| map.teams.iter().any(|t| t.team == *x);
        let fine = match &self.architecture.ownership.chosen {
            Some(About::Team(x)) => there(x),
            Some(About::Between(a, b)) => there(a) && there(b),
            None => true,
        };
        if !fine {
            self.architecture.ownership.chosen = None;
        }
        if self.architecture.ownership.as_table {
            self.split(ui, Self::owners_table, Self::owners_pane);
        } else {
            self.split(ui, Self::owners_picture, Self::owners_pane);
        }
    }

    // --------------------------------------------------------------------------- the picture

    fn owners_picture(&mut self, ui: &mut Ui) {
        let map = self.owners_map();
        let o = &self.architecture.ownership;
        let (inside, unowned, chosen) = (o.inside, o.unowned, o.chosen.clone());
        let wanted = plain_name(&o.search);
        let shown: Vec<usize> = (0..map.teams.len()).filter(|i| unowned || map.teams[*i].team.is_some()).collect();
        if !map.teams.iter().any(|t| t.team.is_some()) {
            let about = (t("arch.no_teams", "There are no teams yet"), t("arch.no_teams_map", "Add one on the page of teams. Then choose at the side of an object who owns it."));
            nothing_here(ui, true, about);
            return;
        }
        let (r, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let v = ui.visuals().clone();
        let dark = v.dark_mode;
        let p = ui.painter_at(r);
        // all of it has to fit, with the names below
        let ends = |x: usize, f: fn(f64, f64) -> f64, by: f64, first: f64| shown.iter().map(|i| map.teams[*i].at[x] + by * map.teams[*i].radius).fold(first, f);
        let (x1, x2, y1, y2) = (ends(0, f64::min, -1.0, f64::MAX), ends(0, f64::max, 1.0, f64::MIN), ends(1, f64::min, -1.0, f64::MAX), ends(1, f64::max, 1.0, f64::MIN));
        let room = r.shrink2(vec2(24.0, 26.0));
        let scale = (room.width() / (x2 - x1).max(0.1) as f32).min(room.height() / (y2 - y1).max(0.1) as f32).min(120.0);
        let mid = [(x1 + x2) / 2.0, (y1 + y2) / 2.0];
        let at = |i: usize| -> Pos2 { let t = &map.teams[i]; room.center() + vec2((t.at[0] - mid[0]) as f32, (t.at[1] - mid[1]) as f32) * scale };
        let radius = |i: usize| map.teams[i].radius as f32 * scale;
        let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|p| r.contains(*p) && ui.rect_contains_pointer(r));
        let mut near = pointer.and_then(|q| shown.iter().copied().find(|i| at(*i).distance(q) <= radius(*i) + 3.0));
        if near.is_none() && let Some(About::Team(x)) = &chosen {
            near = shown.iter().copied().find(|i| map.teams[*i].team == *x);
        }
        let pair = if let Some(About::Between(a, b)) = &chosen { Some([a, b]) } else { None };
        let is_pair = |e: [usize; 2]| pair.is_some_and(|q| e.iter().all(|i| q.contains(&&map.teams[*i].team)));
        let most = map.between.iter().map(|b| b.connections.len()).max().unwrap_or(1) as f32;
        let touches = |i: usize| near.is_none_or(|n| n == i || map.between.iter().any(|b| b.ends.contains(&n) && b.ends.contains(&i)));
        let mut clicked = None;
        let lines: Vec<_> = map.between.iter().filter(|b| b.ends.iter().all(|e| shown.contains(e))).collect();
        for b in &lines {
            let [i, j] = b.ends;
            let (a, z) = (at(i), at(j));
            let way = (z - a).normalized();
            let (a, z) = (a + way * radius(i), z - way * radius(j));
            let strong = near.is_some_and(|n| b.ends.contains(&n)) || is_pair(b.ends);
            let faint = (near.is_some() || pair.is_some()) && !strong;
            let n = b.connections.len() as f32;
            let color = if strong { accent(dark) } else { v.text_color().gamma_multiply(if faint { 0.10 } else { 0.30 }) };
            p.line_segment([a, z], Stroke::new(1.5 + 8.0 * (n / most).sqrt(), color));
        }
        for i in &shown {
            let o = &map.teams[*i];
            let (c, k) = (at(*i), radius(*i));
            let color = color_of(o, dark);
            let name = name_of(o);
            let fits = wanted.is_empty() || plain_name(&name).contains(&wanted);
            let faint = !fits || !touches(*i) || pair.is_some_and(|q| !q.contains(&&o.team));
            let a = if faint { 0.35 } else { 1.0 };
            let on = chosen == Some(About::Team(o.team.clone()));
            let hit = Rect::from_center_size(c, vec2(k, k) * 2.0);
            let resp = ui.interact(hit, ui.scope_id().with(("team", &o.team)), Sense::click());
            let n = o.count(inside);
            let label = fill("arch.owns_n", "{name}: {n} owned", &[("name", &name), ("n", &n.to_string())]);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &label));
            p.circle_filled(c, k, v.panel_fill);
            p.circle(c, k, color.gamma_multiply(if n == 0 { 0.05 } else { 0.24 } * a), Stroke::new(if on || resp.has_focus() { 3.5 } else { 2.0 }, color.gamma_multiply(a)));
            let ink = v.text_color().gamma_multiply(if faint { 0.5 } else { 1.0 });
            let mut job = egui::text::LayoutJob::simple(visual(&name), FontId::proportional(13.5), ink, (k * 1.7).max(58.0));
            job.wrap.max_rows = 2;
            job.halign = egui::Align::Center;
            let g = p.layout_job(job);
            let number = p.layout_no_wrap(n.to_string(), FontId::proportional(12.5), v.weak_text_color());
            let high = g.size().y + number.size().y;
            let top = c.y - high / 2.0;
            p.galley(pos2(c.x, top), g.clone(), ink);
            p.galley(pos2(c.x - number.size().x / 2.0, top + g.size().y), number, v.weak_text_color());
            if resp.clicked() {
                clicked = Some(About::Team(o.team.clone()));
            }
        }
        // how many lie between is on the lines, where they can be clicked. With many lines only on those that matter now
        let mut taken: Vec<Rect> = vec![];
        for b in &lines {
            let strong = near.is_some_and(|n| b.ends.contains(&n)) || is_pair(b.ends);
            let [i, j] = b.ends;
            let (a, z) = (at(i), at(j));
            let way = (z - a).normalized();
            let long = a.distance(z) - radius(i) - radius(j);
            let names = [name_of(&map.teams[i]), name_of(&map.teams[j])];
            let n = b.connections.len().to_string();
            let g = p.layout_no_wrap(n.clone(), FontId::proportional(12.0), v.text_color());
            // in the middle, or beside it if something is there
            let spot = |part: f32| Rect::from_center_size(a + way * (radius(i) + long * part), g.size() + vec2(12.0, 5.0));
            let free = |r: &Rect| !taken.iter().any(|t: &Rect| t.expand(2.0).intersects(*r)) && !shown.iter().any(|k| *k != i && *k != j && r.distance_to_pos(at(*k)) < radius(*k));
            let found = [0.5, 0.36, 0.64, 0.22, 0.78].map(spot).into_iter().find(free);
            let over = found.is_none();
            let at = found.unwrap_or(spot(0.5));
            taken.push(at);
            if over && !strong {
                continue;
            }
            let resp = ui.interact(at.expand(3.0), ui.scope_id().with(("between", &map.teams[i].team, &map.teams[j].team)), Sense::click());
            let label = fill("arch.between_n", "Between {a} and {b}: {n}", &[("a", &names[0]), ("b", &names[1]), ("n", &n)]);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, is_pair(b.ends), &label));
            if strong || lines.len() <= 24 || resp.hovered() || resp.has_focus() {
                let edge = if strong || resp.hovered() || resp.has_focus() { accent(dark) } else { v.widgets.noninteractive.bg_stroke.color };
                p.rect(at, 8.0, v.panel_fill, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
                p.galley(at.center() - g.size() / 2.0, g, v.text_color());
            }
            if resp.on_hover_text(visual(&label)).clicked() {
                clicked = Some(About::Between(map.teams[i].team.clone(), map.teams[j].team.clone()));
            }
        }
        if let Some(c) = clicked {
            let o = &mut self.architecture.ownership;
            o.chosen = if o.chosen.as_ref() == Some(&c) { None } else { Some(c) };
        }
    }

    // ----------------------------------------------------------------------------- the table

    fn owners_table(&mut self, ui: &mut Ui) {
        let map = self.owners_map();
        let mut table = std::mem::take(&mut self.architecture.ownership.table);
        let (inside, unowned, chosen) = { let o = &self.architecture.ownership; (o.inside, o.unowned, o.chosen.clone()) };
        let wanted = plain_name(&self.architecture.ownership.search);
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let of = |o: &Owned, tier: Tier| {
            let count = |l: &[Id]| l.iter().filter(|i| m.objects.get(*i).and_then(|o| Tier::of(o.kind)) == Some(tier)).count();
            count(&o.own) + if inside { count(&o.within) } else { 0 }
        };
        let across = |i: usize| map.between.iter().filter(|b| b.ends.contains(&i)).map(|b| b.connections.len()).sum::<usize>();
        let mut rows: Vec<usize> = (0..map.teams.len()).filter(|i| (unowned || map.teams[*i].team.is_some()) && plain_name(&name_of(&map.teams[*i])).contains(&wanted)).collect();
        rows.sort_by_cached_key(|i| {
            let o = &map.teams[*i];
            let n = match table.sort.by {
                Column::Usage => o.count(inside),
                Column::Steps => across(*i),
                _ => 0,
            };
            (n, plain_name(&name_of(o)), *i)
        });
        if table.sort.down {
            rows.reverse();
        }
        count_line(ui, rows.len(), map.teams.len(), 0);
        if rows.is_empty() {
            let about = (t("arch.no_teams", "There are no teams yet"), t("arch.no_teams_map", "Add one on the page of teams. Then choose at the side of an object who owns it."));
            if nothing_here(ui, map.teams.is_empty(), about) {
                self.architecture.ownership.search.clear();
            }
            self.architecture.ownership.table = table;
            return;
        }
        let key = |i: usize| map.teams[i].team.clone().unwrap_or_default();
        match &chosen {
            Some(About::Team(x)) => {
                let k = x.clone().unwrap_or_default();
                if !table.chosen.has(&k) {
                    table.chosen.only(&k);
                }
            }
            _ => table.chosen.clear(),
        }
        let ids: Vec<Id> = rows.iter().map(|i| key(*i)).collect();
        if self.dialog.is_none() {
            table.keys(ui, &ids);
        }
        if let Some(last) = table.chosen.ids.last().cloned().filter(|_| table.chosen.ids.len() > 1) {
            table.chosen.only(&last);
        }
        let cols = [
            Col { name: t("arch.name", "Name"), width: -1.6, sort: Some(Column::Name) },
            Col { name: t("arch.owns", "Owns"), width: 70.0, sort: Some(Column::Usage) },
            Col { name: tier_word(Tier::Systems), width: 78.0, sort: None },
            Col { name: tier_word(Tier::Apps), width: 122.0, sort: None },
            Col { name: tier_word(Tier::Components), width: 96.0, sort: None },
            Col { name: t("arch.with_others", "Connections with others"), width: 176.0, sort: Some(Column::Steps) },
        ];
        let mut marks = std::mem::take(&mut table.chosen);
        let dark = self.prefs.dark;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let (n, o) = (rows[i], &map.teams[rows[i]]);
            let id = key(n);
            let name = name_of(o);
            let resp = ground(ui, r, if id.is_empty() { "nobody" } else { &id }, &fill("arch.owns_n", "{name}: {n} owned", &[("name", &name), ("n", &o.count(inside).to_string())]), marks.has(&id));
            let ink = ui.visuals().text_color();
            ui.painter().circle_filled(pos2(cells[0].left() + 7.0, r.center().y), 5.0, color_of(o, dark));
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 20.0), &visual(&name), ink, 13.5);
            let numbers = [o.count(inside), of(o, Tier::Systems), of(o, Tier::Apps), of(o, Tier::Components), across(n)];
            for (c, n) in cells[1..].iter().zip(numbers) {
                cell(ui.painter(), *c, &n.to_string(), if n == 0 { ui.visuals().weak_text_color() } else { ink }, 13.0);
            }
            if resp.clicked() {
                marks.only(&id);
            }
        });
        let one = marks.one().cloned();
        table.chosen = marks;
        self.architecture.ownership.table = table;
        if let Some(id) = one {
            self.architecture.ownership.chosen = Some(About::Team(Some(id).filter(|i| !i.is_empty())));
        }
    }

    // --------------------------------------------------------------------------- at the side

    fn owners_pane(&mut self, ui: &mut Ui) {
        let map = self.owners_map();
        let chosen = self.architecture.ownership.chosen.clone();
        let find = |x: &Option<Id>| map.teams.iter().position(|t| t.team == *x);
        match chosen {
            None => self.coverage(ui, &map),
            Some(About::Team(x)) => {
                if let Some(i) = find(&x) {
                    self.about_owner(ui, &map, i);
                }
            }
            Some(About::Between(a, b)) => {
                if let (Some(i), Some(j)) = (find(&a), find(&b)) {
                    self.about_between(ui, &map, i, j);
                }
            }
        }
    }

    fn pane_title(&mut self, ui: &mut Ui, title: &str) {
        ui.horizontal(|ui| {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 30.0, 24.0), Sense::hover());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, title));
            cell(ui.painter(), r, &visual(title), ui.visuals().text_color(), 15.5);
            if icon_button(ui, icons::CLOSE, t("arch.back_to_all", "Back to all of them"), false, true, 24.0, "").clicked() {
                self.architecture.ownership.chosen = None;
                self.architecture.ownership.table.chosen.clear();
            }
        });
    }

    fn coverage(&mut self, ui: &mut Ui, map: &Map) {
        head(ui, t("arch.coverage", "How much has an owner"));
        let all = map.share();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} %", all.of_hundred(false))).size(26.0));
            let of = [("own", all.own.to_string()), ("all", all.all.to_string()), ("percent", all.of_hundred(true).to_string())];
            let of: Vec<(&str, &str)> = of.iter().map(|(a, b)| (*a, b.as_str())).collect();
            ui.vertical(|ui| {
                ui.label(RichText::new(fill("arch.owned_of", "{own} of {all} have one of their own", &of)).size(12.5));
                ui.label(RichText::new(fill("arch.owned_with", "{percent} % with what's inside of those", &of)).size(12.0).weak());
            });
        });
        ui.add_space(4.0);
        for tier in Tier::ALL {
            share_bar(ui, tier_word(tier), &map.shares.get(&tier).copied().unwrap_or_default());
        }
        ui.horizontal(|ui| {
            for (strong, words) in [(1.0, t("arch.owned_itself", "Its own")), (0.45, t("arch.owned_by_place", "By what it's in"))] {
                let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                ui.painter().rect_filled(r, 3.0, accent(ui.visuals().dark_mode).gamma_multiply(strong));
                ui.label(RichText::new(words).size(11.5).weak());
            }
        });
        ui.add_space(4.0);
        let about = t("arch.coverage_about", "Counted are systems, apps, stores and components of your own that are still there. People, groups, code and nodes aren't, and nothing that's external or in something external.");
        wrapped(ui, about, |t| t.size(12.0).weak());
        let nobody = map.teams.iter().find(|t| t.team.is_none()).map_or(0, |t| t.own.len());
        if nobody > 0 && Self::way(ui, Page::Objects.icon(), &fill("arch.nobody_owns", "Nobody owns: {n}", &[("n", &nobody.to_string())]), true) {
            self.architecture.ownership.chosen = Some(About::Team(None));
        }
        if !map.between.is_empty() {
            head(ui, t("arch.most_between", "Most lies between"));
            let mut l: Vec<_> = map.between.iter().collect();
            l.sort_by_key(|b| (std::cmp::Reverse(b.connections.len()), b.ends));
            for b in l.into_iter().take(8) {
                let [i, j] = b.ends;
                let text = format!("{} – {}  ·  {}", name_of(&map.teams[i]), name_of(&map.teams[j]), b.connections.len());
                if Self::way(ui, Page::Connections.icon(), &visual(&text), true) {
                    self.architecture.ownership.chosen = Some(About::Between(map.teams[i].team.clone(), map.teams[j].team.clone()));
                }
            }
        }
        ui.add_space(12.0);
    }

    fn about_owner(&mut self, ui: &mut Ui, map: &Map, i: usize) {
        let o = &map.teams[i];
        self.pane_title(ui, &name_of(o));
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        if let Some(d) = o.team.as_ref().and_then(|t| m.teams.get(t)).filter(|t| !t.description.is_empty()) {
            wrapped(ui, &d.description, |t| t.weak());
        }
        let between: Vec<_> = map.between.iter().filter(|b| b.ends.contains(&i)).collect();
        if o.count(true) == 0 {
            ui.label(RichText::new(t("arch.owns_nothing", "Nothing yet")).weak());
        }
        let mut to = None;
        for (l, inside) in [(&o.own, false), (&o.within, true)] {
            if inside && !l.is_empty() {
                ui.add_space(6.0);
                wrapped(ui, t("arch.in_what_it_owns", "In what it owns, without an owner of their own"), |t| t.size(12.0).weak());
            }
            for tier in Tier::ALL {
                let l: Vec<&Id> = l.iter().filter(|x| m.objects.get(*x).and_then(|o| Tier::of(o.kind)) == Some(tier)).collect();
                if l.is_empty() {
                    continue;
                }
                head(ui, &format!("{} ({})", tier_word(tier), l.len()));
                for x in l.iter().take(40) {
                    let Some(o) = m.objects.get(*x) else { continue };
                    if Self::way(ui, kind_icon(o.kind), &visual(&m.path_of(x)), true) {
                        to = Some((*x).clone());
                    }
                }
                if l.len() > 40 {
                    ui.label(RichText::new(fill("arch.n_more", "{n} more", &[("n", &(l.len() - 40).to_string())])).size(12.0).weak());
                }
            }
        }
        if let Some(x) = to {
            return self.show_row(Kind::Object, &x);
        }
        if !between.is_empty() {
            head(ui, t("arch.connected_with", "Connected with"));
            for b in between {
                let j = if b.ends[0] == i { b.ends[1] } else { b.ends[0] };
                let text = format!("{}  ·  {}", name_of(&map.teams[j]), b.connections.len());
                if Self::way(ui, Page::Connections.icon(), &visual(&text), true) {
                    self.architecture.ownership.chosen = Some(About::Between(map.teams[b.ends[0]].team.clone(), map.teams[b.ends[1]].team.clone()));
                }
            }
        }
        ui.add_space(6.0);
        let want = o.team.clone().map_or(Want::None, Want::One);
        if Self::way(ui, Page::Objects.icon(), t("arch.show_in_table", "Show in the table"), true) {
            return self.show_rows(Page::Objects, Filter { team: want, ..Default::default() });
        }
        if let Some(t_) = &o.team
            && Self::way(ui, Page::Teams.icon(), t("arch.edit_team", "On the page of teams"), true)
        {
            self.turn_to(Page::Teams);
            self.architecture.teams.table.chosen.only(t_);
        }
        ui.add_space(12.0);
    }

    fn about_between(&mut self, ui: &mut Ui, map: &Map, i: usize, j: usize) {
        let (a, b) = (name_of(&map.teams[i]), name_of(&map.teams[j]));
        self.pane_title(ui, &fill("arch.between_these", "{a} and {b}", &[("a", &a), ("b", &b)]));
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let l = map.between.iter().find(|x| x.ends == [i.min(j), i.max(j)]).map(|b| b.connections.clone()).unwrap_or_default();
        head(ui, &format!("{} ({})", t("arch.connections", "Connections"), l.len()));
        let mut l: Vec<(String, Id)> = l.into_iter().map(|c| (connection_name(&m, &c), c)).collect();
        l.sort_by_cached_key(|c| (plain_name(&c.0), c.1.clone()));
        for (name, c) in l.iter().take(100) {
            if Self::way(ui, Page::Connections.icon(), &visual(name), true) {
                return self.show_row(Kind::Connection, c);
            }
        }
        if l.len() > 100 {
            ui.label(RichText::new(fill("arch.n_more", "{n} more", &[("n", &(l.len() - 100).to_string())])).size(12.0).weak());
        }
        for k in [i, j] {
            if Self::way(ui, Page::Teams.icon(), &fill("arch.what_it_owns", "What {name} owns", &[("name", &name_of(&map.teams[k]))]), true) {
                self.architecture.ownership.chosen = Some(About::Team(map.teams[k].team.clone()));
            }
        }
        ui.add_space(12.0);
    }
}

/// How much of a level has an owner, as a bar with the numbers.
fn share_bar(ui: &mut Ui, name: &str, s: &Share) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 4.0, 34.0), Sense::hover());
    let text = fill("arch.share_text", "{own} of {all}, {within} more by what they're in", &[("own", &s.own.to_string()), ("all", &s.all.to_string()), ("within", &s.within.to_string())]);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, format!("{name}: {text}")));
    let v = ui.visuals();
    cell(ui.painter(), Rect::from_min_size(r.min, vec2(r.width() - 60.0, 18.0)), name, v.text_color(), 12.5);
    let words = if s.all == 0 { "–".to_string() } else { format!("{} / {}", s.own, s.all) };
    ui.painter().text(pos2(r.right(), r.top() + 9.0), Align2::RIGHT_CENTER, words, FontId::proportional(12.0), v.weak_text_color());
    let bar = Rect::from_min_size(pos2(r.left(), r.top() + 20.0), vec2(r.width(), 8.0));
    ui.painter().rect_filled(bar, 4.0, v.widgets.noninteractive.bg_stroke.color);
    let part = |n: usize| if s.all == 0 { 0.0 } else { bar.width() * n as f32 / s.all as f32 };
    let color = accent(v.dark_mode);
    if s.within > 0 {
        ui.painter().rect_filled(bar.with_max_x(bar.left() + part(s.own + s.within)), 4.0, v.panel_fill.lerp_to_gamma(color, 0.45));
    }
    if s.own > 0 {
        ui.painter().rect_filled(bar.with_max_x(bar.left() + part(s.own).max(4.0)), 4.0, color);
    }
    resp.on_hover_text(text);
}
