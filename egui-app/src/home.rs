//! The home screen: a small task list. The logic lives in `tasks.rs`; this only draws it.

use eframe::egui;

use crate::tasks::Tasks;

#[derive(Default)]
pub struct Home {
    tasks: Tasks,
    /// The text in the input box, not yet added.
    draft: String,
}

impl Home {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let input = ui.add(egui::TextEdit::singleline(&mut self.draft).hint_text("New task"));
            let entered =
                input.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            if (ui.button("Add").clicked() || entered) && self.tasks.add(&self.draft) {
                self.draft.clear();
                input.request_focus();
            }
        });
        ui.horizontal(|ui| {
            ui.label(format!("{} open", self.tasks.open_count()));
            if ui.button("Clear done").clicked() {
                self.tasks.clear_done();
            }
        });
        ui.separator();

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                for task in &mut self.tasks.items {
                    ui.checkbox(&mut task.done, task.text.as_str());
                }
            });
    }
}
