// Release builds start without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod home;
{%- if settings %}
mod settings;
{%- endif %}
mod tasks;

use eframe::egui;
{%- if settings %}

use settings::Settings;
{%- endif %}

const NAME: &str = "{{project-name}}";

fn main() -> eframe::Result {
{%- if settings %}
    let settings = settings::path()
        .as_deref()
        .map(Settings::load)
        .unwrap_or_default();
    let size = [settings.width, settings.height];
{%- else %}
    let size = [800.0, 600.0];
{%- endif %}
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(NAME)
            .with_inner_size(size)
            .with_min_inner_size([320.0, 240.0]),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        NAME,
        options,
{%- if settings %}
        Box::new(|creation| Ok(Box::new(app::App::new(&creation.egui_ctx, settings)))),
{%- else %}
        Box::new(|creation| Ok(Box::new(app::App::new(&creation.egui_ctx)))),
{%- endif %}
    )
}
