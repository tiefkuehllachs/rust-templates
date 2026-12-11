//! The app: a top bar with the name and a theme switch, the screen below it.
//!
//! A new screen is one module with a struct and `fn ui(&mut self, ui)` (see `home.rs`), one field
//! in `App` and one call in `App::ui`.

use eframe::egui;

use crate::home::Home;

pub struct App {
    home: Home,
}

impl App {
    pub fn new(ctx: &egui::Context) -> Self {
        ctx.set_theme(egui::Theme::Dark);
        Self {
            home: Home::default(),
        }
    }

    fn top_bar(ui: &mut egui::Ui) {
        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(crate::NAME);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let dark = ui.ctx().theme() == egui::Theme::Dark;
                    if ui.button(if dark { "Light" } else { "Dark" }).clicked() {
                        let theme = if dark {
                            egui::Theme::Light
                        } else {
                            egui::Theme::Dark
                        };
                        ui.ctx().set_theme(theme);
                    }
                });
            });
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        Self::top_bar(ui);
        egui::CentralPanel::default().show(ui, |ui| {
            self.home.ui(ui);
        });
    }
}
