//! Pages about the whole model, which are shown in place of a diagram. Each is in a file of its own.

use super::App;
use crate::icons;
use crate::lang::{t, visual};
use crate::ui::{TOP, icon_button};
use egui::{Context, Rect, RichText, Sense, Ui, UiBuilder, pos2, vec2};

/// What a tab with an architecture project shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Page {
    #[default]
    Diagram,
    Overview,
    Diagrams,
    Objects,
    Connections,
    Dependencies,
    Viewer,
    Environments,
    /// What was brought where and when.
    Releases,
    /// Tiles with numbers, and how they were.
    Dashboards,
    Flows,
    Tags,
    Technologies,
    /// These by use and by decision.
    Radar,
    Teams,
    /// Who owns what, and what lies between.
    Ownership,
    Decisions,
    /// What's agreed between those that offer an interface and those that use it.
    Contracts,
    /// What messages go through.
    Channels,
    Documents,
    /// What people and programs noted beside the model.
    Memory,
    /// Which agents work on what.
    Agents,
    Drafts,
    History,
    /// What's worth a look in how things are put together.
    Findings,
    /// What's to be so, in the model and in the code.
    Rules,
    /// Where things are in the code, and what of the model is there.
    Code,
    /// What isn't right with it, or isn't known.
    Health,
    /// What people say. Only of a landscape on a server.
    Comments,
    /// Not listed, as it's only there once it's asked for.
    Import,
    /// A flow as a picture of its own. Not listed either.
    Told,
}

impl Page {
    /// Those there are, in the order they're listed at the side.
    pub const ALL: &[Page] = &[
        Page::Overview,
        Page::Dashboards,
        Page::Diagrams,
        Page::Objects,
        Page::Connections,
        Page::Flows,
        Page::Dependencies,
        Page::Viewer,
        Page::Environments,
        Page::Contracts,
        Page::Channels,
        Page::Releases,
        Page::Tags,
        Page::Technologies,
        Page::Radar,
        Page::Teams,
        Page::Ownership,
        Page::Documents,
        Page::Decisions,
        Page::Memory,
        Page::Agents,
        Page::Drafts,
        Page::History,
        Page::Findings,
        Page::Rules,
        Page::Code,
        Page::Health,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Page::Diagram => t("arch.diagram", "Diagram"),
            Page::Overview => t("arch.overview", "Overview"),
            Page::Diagrams => t("arch.diagrams", "Diagrams"),
            Page::Objects => t("arch.objects", "Objects"),
            Page::Connections => t("arch.connections", "Connections"),
            Page::Dependencies => t("arch.dependencies", "Dependencies"),
            Page::Viewer => t("arch.viewer", "Model viewer"),
            Page::Flows => t("arch.flows", "Flows"),
            Page::Tags => t("arch.tags", "Tags"),
            Page::Technologies => t("arch.technologies", "Technologies"),
            Page::Teams => t("arch.teams", "Teams"),
            Page::Radar => t("arch.radar", "Radar"),
            Page::Ownership => t("arch.ownership", "Ownership"),
            Page::Findings => t("arch.findings", "Findings"),
            Page::Rules => t("arch.rules", "Rules"),
            Page::Code => t("arch.code_page", "Code"),
            Page::Decisions => t("arch.decisions", "Decisions"),
            Page::Contracts => t("arch.contracts", "Contracts"),
            Page::Channels => t("arch.channels", "Channels"),
            Page::Documents => t("arch.documents", "Documents"),
            Page::Memory => t("arch.memory", "Memory"),
            Page::Agents => t("arch.agents", "Agents"),
            Page::Drafts => t("arch.proposals", "Proposals"),
            Page::History => t("arch.history", "History"),
            Page::Health => t("arch.health", "Health check"),
            Page::Comments => t("arch.comments", "Comments"),
            Page::Import => t("arch.import", "Import"),
            Page::Environments => t("arch.environments", "Environments"),
            Page::Releases => t("arch.releases", "Releases"),
            Page::Dashboards => t("arch.dashboards", "Dashboards"),
            Page::Told => t("arch.flow", "Flow"),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Page::Diagram => icons::DIAGRAM,
            Page::Health => super::comments::HEALTH,
            Page::Comments => super::comments::TALK,
            Page::Overview => icons::STAR,
            Page::Diagrams => icons::MAP,
            Page::Objects => "M3 4 L7 4 L7 8 L3 8 Z M10 6 L17 6 M3 12 L7 12 L7 16 L3 16 Z M10 14 L17 14",
            Page::Connections => "M3 6 L17 6 M13.5 2.5 L17 6 L13.5 9.5 M17 14 L3 14 M6.5 10.5 L3 14 L6.5 17.5",
            Page::Dependencies => "O10 10 2.5 2.5 O3.5 4 1.5 1.5 O16.5 4 1.5 1.5 O10 17.5 1.5 1.5 M4.7 5 L8 8.2 M15.3 5 L12 8.2 M10 12.5 L10 16",
            Page::Viewer => icons::GRID,
            Page::Environments => super::environments::RUNS,
            Page::Releases => super::delivery::RELEASES,
            Page::Dashboards => super::dashboards::DASHBOARDS,
            Page::Told => super::told::SEQUENCE,
            Page::Flows => super::flows::FLOWS,
            Page::Radar => super::radar::RADAR,
            Page::Ownership => super::ownership::OWNERS,
            Page::Findings => super::findings::LOOK,
            Page::Rules => super::rules::RULES,
            Page::Code => super::code::CODE,
            Page::Tags => "M3 3 L10 3 L17 10 L10 17 L3 10 Z O6.5 6.5 1.2 1.2",
            Page::Technologies => "M7 5 L2.5 10 L7 15 M13 5 L17.5 10 L13 15",
            Page::Decisions => super::decisions::DECISION,
            Page::Contracts => super::contracts::CONTRACT,
            Page::Channels => super::channels::CHANNEL,
            Page::Documents => super::documents::DOCUMENT,
            Page::Memory => super::memory::MEMORY,
            Page::Agents => super::at_work::AGENT,
            Page::Drafts => super::history::PROPOSAL,
            Page::History => super::history::CLOCK,
            Page::Import => "M10 3 L10 13 M6 9 L10 13 L14 9 M4 16.5 L16 16.5",
            Page::Teams => "O7 6.5 3 3 M1.5 16.5 C1.5 10.5 12.5 10.5 12.5 16.5 M12.5 4 C16.5 4 16.5 9.5 12.5 9.5 M14 11.5 C17 12 18.5 13.5 18.5 16.5",
        }
    }
}

impl App {
    /// The page in front, unless it's a diagram or a drawing.
    pub fn page(&self) -> Option<Page> {
        self.arch.as_ref().map(|v| v.page).filter(|p| *p != Page::Diagram)
    }

    pub fn turn_to(&mut self, page: Page) {
        // from anywhere else it's about all of the landscape
        self.architecture.scored.diagram = None;
        self.settle();
        self.keep_rule();
        self.fresh_pages();
        self.ed.selected.clear();
        self.architecture.chooser = None;
        if let Some(v) = &mut self.arch {
            v.page = page;
        }
    }

    /// Lies over the canvas, between what's at its sides.
    pub(super) fn show_page(&mut self, ctx: &Context, page: Page, left: f32, right: f32) {
        let screen = ctx.content_rect();
        let r = Rect::from_min_max(pos2(left, TOP + self.canvas.bar), pos2(screen.right() - right, screen.bottom()));
        // below menus and the panel, which may be loose
        let area = egui::Area::new(egui::Id::unique("page")).order(egui::Order::Background).fixed_pos(r.min).constrain(false);
        area.show(ctx, |ui| {
            ui.set_min_size(r.size());
            ui.interact(r, ui.scope_id().with("page"), Sense::click_and_drag());
            ui.painter().rect_filled(r, 0.0, ui.visuals().panel_fill);
            let mut inner = ui.new_child(UiBuilder::new().max_rect(r.shrink2(vec2(20.0, 14.0))));
            let ui = &mut inner;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(RichText::new(page.name()).size(20.0));
                let of = self.session().map(|s| s.model().landscape.name.clone()).unwrap_or_default();
                ui.label(RichText::new(visual(&of)).weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let back = t("arch.back_to_diagram", "Back to the diagram");
                    if icon_button(ui, icons::CLOSE, back, false, true, 30.0, "").clicked() {
                        self.turn_to(Page::Diagram);
                    }
                });
            });
            ui.add_space(4.0);
            ui.push_id("strip", |ui| self.state_strip(ui));
            ui.add_space(4.0);
            ui.push_id(page, |ui| self.page_body(ui, page));
        });
        self.architecture.typed = ctx.egui_wants_keyboard_input();
    }

    fn page_body(&mut self, ui: &mut Ui, page: Page) {
        self.fresh_pages();
        // one line for each
        match page {
            Page::Diagram => {}
            Page::Overview => self.overview_page(ui),
            Page::Diagrams => self.diagrams_page(ui),
            Page::Dependencies => self.dependencies_page(ui),
            Page::Viewer => self.viewer_page(ui),
            Page::Import => self.import_page(ui),
            Page::Environments => self.environments_page(ui),
            Page::Releases => self.delivery_page(ui),
            Page::Dashboards => self.dashboards_page(ui),
            Page::Told => self.told_page(ui),
            Page::Objects => self.objects_page(ui),
            Page::Connections => self.connections_page(ui),
            Page::Flows => self.flows_page(ui),
            Page::Tags => self.tags_page(ui),
            Page::Technologies => self.technologies_page(ui),
            Page::Teams => self.teams_page(ui),
            Page::Radar => self.radar_page(ui),
            Page::Ownership => self.ownership_page(ui),
            Page::Findings => self.findings_page(ui),
            Page::Rules => self.rules_page(ui),
            Page::Code => self.code_page(ui),
            Page::Decisions => self.decisions_page(ui),
            Page::Contracts => self.contracts_page(ui),
            Page::Channels => self.channels_page(ui),
            Page::Documents => self.documents_page(ui),
            Page::Memory => self.memory_page(ui),
            Page::Agents => self.agents_page(ui),
            Page::Drafts => self.drafts_page(ui),
            Page::History => self.history_page(ui),
            Page::Health => self.health_page(ui),
            Page::Comments => self.comments_page(ui),
        }
    }
}
