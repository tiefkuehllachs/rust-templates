//! The home screen: a counter. Replace it with your own content.

use eframe::egui;

#[derive(Default)]
pub struct Home {
    count: u32,
}

impl Home {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading(format!("Clicked {} times", self.count));
        if ui.button("Click").clicked() {
            self.count += 1;
        }
    }
}
