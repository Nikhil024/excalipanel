//! The app in a page: it has one landscape of the server that the page is from, and nothing else.

use super::{News, UNSENT, js, page};
use crate::app::{App, Ask, Preferences};
use crate::architecture_ui::sharing::Sharing;
use crate::lang::{fill, t, visual};
use crate::shared::Account;
use crate::ui::first_button;
use egui::{Context, OutputCommand, RichText, Ui, vec2};

impl App {
    pub(super) fn in_a_page(ctx: &Context, account: Account, landscape: &str, thread: Option<String>, object: Option<String>) -> App {
        let mut app = App::new(ctx, None, None);
        if let Some(p) = super::settings().and_then(|s| serde_json::from_str::<Preferences>(&s).ok()) {
            crate::lang::set(&p.language);
            app.keep_tool = p.keep_tool;
            app.prefs = p;
        } else {
            app.prefs.system_theme = true;
        }
        // it asks services with keys of one's own, and a page has nowhere safe for those
        app.prefs.architecture_ai.on = false;
        app.describe.by_hand = true;
        app.save_preferences();
        // it's known who writes here
        app.prefs.author = account.name.clone();
        // tests in a browser click on things, and those have to stay where they are
        if !cfg!(feature = "browser-tests") {
            app.follow_system_motion();
        }
        let server = account.server.clone();
        app.architecture.sharing = Sharing::of(account);
        app.architecture.comments.wanted = thread;
        app.architecture.sharing.object_to_show = object.map(|o| (landscape.to_string(), o));
        app.open_shared(ctx, &server, landscape);
        app
    }

    /// Takes in what happened to the page.
    pub(crate) fn hear_page(&mut self, ctx: &Context) {
        UNSENT.set(self.unsent());
        for n in page(|p| std::mem::take(&mut p.news)) {
            // whatever is typed in gets it from the browser itself
            let here = !self.at_home() && self.dialog.is_none() && self.page().is_none();
            match n {
                News::Text { text, plain } if here && !self.view => {
                    let at = self.canvas.paste_position();
                    if plain { self.paste_plain(&text, at) } else { self.paste_text(&text) }
                }
                News::Picture(b) if here && !self.view => {
                    let at = self.canvas.paste_position();
                    self.insert_image(ctx, "image/png", &b, at);
                }
                News::Dropped(p) if !self.at_home() && self.dialog.is_none() => {
                    if !self.take_dropped_here(std::slice::from_ref(&p)) {
                        self.take_dropped(ctx, &p);
                    }
                }
                News::Text { .. } | News::Picture(_) | News::Dropped(_) => {}
                News::Shut => self.tell(fill("arch.cant_paste", "The browser doesn't let this page read the clipboard. Press {keys} instead", &[("keys", "Ctrl+V")])),
                News::Back => self.back_again(ctx),
                // the browser takes Escape for itself then
                News::Small => self.stop_presenting(),
            }
        }
    }

    /// What's dropped goes onto the diagram, as nothing else can be opened here.
    fn take_dropped(&mut self, ctx: &Context, p: &std::path::Path) {
        let ending = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let drawing = || super::read(p).is_ok_and(|b| crate::embed::can_have(p) && crate::embed::drawing(&b).is_some());
        match &*ending {
            _ if self.view => self.tell_no_right(),
            "yaml" | "yml" | "json" | "mmd" | "mermaid" | "dsl" | "c4" | "likec4" | "zip" => {
                if self.may("replace") { self.import_file(ctx, p) } else { self.tell_no_right() }
            }
            "excalidraw" => self.bring_in(ctx, p),
            _ if drawing() => self.bring_in(ctx, p),
            _ => {
                let at = self.canvas.paste_position();
                self.insert_image_file(ctx, p, at);
            }
        }
    }

    /// Has somebody choose a file, or gives one to the browser. A page can't choose where it goes.
    pub(crate) fn answer_in_page(&mut self, ctx: &Context, ask: Ask) {
        if ask.saves() {
            // a name can have what's a folder in a path
            let path = self.name_for(ask).replace(['/', '\\'], "-").into();
            return self.answered(ctx, ask, vec![path]);
        }
        let answer = super::choose(ask.kind().1, matches!(ask, Ask::Image | Ask::Manifests | Ask::Attach | Ask::Pages));
        self.wait_for_dialog(ask, web_time::Instant::now(), answer);
    }

    /// Has the page copy what's to be copied, as it knows how to without https as well.
    pub(crate) fn copy_in_page(output: &mut egui::PlatformOutput) {
        output.commands.retain(|c| match c {
            OutputCommand::CopyText(s) => {
                js::copy(s);
                false
            }
            _ => true,
        });
    }

    /// Whoever isn't signed in any more is told so, and can go on. What they do waits until they are again.
    pub(crate) fn show_signed_out(&mut self, ctx: &Context) {
        let Some(x) = self.shared().filter(|_| self.architecture.sharing.gone) else { return };
        let (account, landscape) = (x.account.clone(), x.landscape.clone());
        let n = self.unsent();
        let window = egui::Window::new("signed out").title_bar(false).resizable(false).anchor(egui::Align2::CENTER_TOP, vec2(0.0, crate::ui::TOP + 12.0));
        window.show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(RichText::new(visual(&fill("arch.gone_title", "You aren't signed in as {name} any more", &[("name", &account.name)]))).strong());
            let what = match n {
                0 => t("arch.gone_all_sent", "All that you did is sent. Sign in again to go on.").to_string(),
                n => fill("arch.gone_unsent", "What you did and isn't sent yet ({n}) is still here, as long as you don't close this tab. Sign in again, and come back to it.", &[("n", &n.to_string())]),
            };
            crate::ui::wrapped(ui, &what, |t| t);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if first_button(ui, t("arch.sign_in_again", "Sign in in another tab"), vec2(180.0, 28.0)).clicked() {
                    js::open_outside(&format!("/edit/{landscape}/signed-in?as={}", account.user));
                }
                if ui.button(t("arch.try_again", "Try again")).clicked() {
                    self.back_again(ctx);
                }
            });
        });
    }

    /// What's there while no landscape is: it's still coming, or it isn't for whoever looks any more.
    pub(crate) fn show_nothing_open(&mut self, ui: &mut Ui) {
        ui.painter().rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.36).max(40.0));
            let Some(why) = self.architecture.sharing.over.clone() else {
                ui.spinner();
                ui.add_space(8.0);
                ui.label(t("arch.opening_it", "Opening the landscape…"));
                return;
            };
            ui.set_max_width(480.0);
            ui.label(RichText::new(visual(&why)).size(16.0));
            ui.add_space(16.0);
            if first_button(ui, t("arch.to_all_landscapes", "To your landscapes"), vec2(180.0, 32.0)).clicked() {
                js::go("/");
            }
            ui.add_space(6.0);
            if ui.button(t("arch.try_again", "Try again")).clicked() {
                js::go("");
            }
        });
    }
}
