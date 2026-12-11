//! The home screen: a name field and the greeting from the core crate. Replace it with your own
//! content; the logic belongs in `crates/core`.

use eframe::egui;

#[derive(Default)]
pub struct Home {
    name: String,
}

impl Home {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut self.name);
        });
        ui.heading({{crate_name}}_core::greeting(&self.name));
    }
}
