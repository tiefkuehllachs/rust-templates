//! The app: a top bar with the name and a theme switch, the screen below it.
//!
//! A new screen is one module with a struct and `fn ui(&mut self, ui)` (see `home.rs`), one field
//! in `App` and one call in `App::ui`.

use eframe::egui;

use crate::home::Home;
{%- if settings %}
use crate::settings::{self, Settings, Theme};
{%- endif %}

pub struct App {
    home: Home,
{%- if settings %}
    settings: Settings,
{%- endif %}
}

impl App {
{%- if settings %}
    pub fn new(ctx: &egui::Context, settings: Settings) -> Self {
        ctx.set_theme(match settings.theme {
            Theme::Dark => egui::Theme::Dark,
            Theme::Light => egui::Theme::Light,
        });
        Self {
            home: Home::default(),
            settings,
        }
    }

    /// Keeps the window size and theme in the settings, so they are ready to save on exit.
    fn remember_window(&mut self, ctx: &egui::Context) {
        let (size, minimized) = ctx.input(|input| {
            let viewport = input.viewport();
            (
                viewport.inner_rect.map(|rect| rect.size()),
                viewport.minimized,
            )
        });
        if let Some(size) = size
            && minimized != Some(true)
        {
            self.settings.set_size(size.x, size.y);
        }
        self.settings.theme = match ctx.theme() {
            egui::Theme::Dark => Theme::Dark,
            egui::Theme::Light => Theme::Light,
        };
    }
{%- else %}
    pub fn new(ctx: &egui::Context) -> Self {
        ctx.set_theme(egui::Theme::Dark);
        Self {
            home: Home::default(),
        }
    }
{%- endif %}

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
{%- if settings %}
        self.remember_window(ui.ctx());
{%- endif %}
        Self::top_bar(ui);
        egui::CentralPanel::default().show(ui, |ui| {
            self.home.ui(ui);
        });
    }
{%- if settings %}

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let Some(path) = settings::path() else {
            return;
        };
        if let Err(error) = self.settings.save(&path) {
            eprintln!("could not save settings to {}: {error}", path.display());
        }
    }
{%- endif %}
}
