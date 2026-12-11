//! The plugin window: one slider for the gain.

use crate::{{crate_name | pascal_case}}Params;
use nih_plug::prelude::Editor;
use nih_plug_egui::{EguiState, create_egui_editor, egui, widgets};
use std::sync::Arc;

pub fn default_state() -> Arc<EguiState> {
    EguiState::from_size(300, 120)
}

pub fn create(params: Arc<{{crate_name | pascal_case}}Params>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        params.editor_state.clone(),
        (),
        |_, _| {},
        move |egui_ctx, setter, _state| {
            egui::CentralPanel::default().show(egui_ctx, |ui| {
                ui.label("Gain");
                ui.add(widgets::ParamSlider::for_param(&params.gain, setter));
            });
        },
    )
}
