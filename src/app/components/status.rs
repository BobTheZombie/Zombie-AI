use eframe::egui::{self, RichText};

use crate::app::state::IdeState;

pub struct StatusPanel;

impl StatusPanel {
    pub fn ui(ui: &mut egui::Ui, state: &mut IdeState) {
        ui.heading("Operations Timeline");
        egui::ScrollArea::vertical()
            .max_height(120.0)
            .show(ui, |ui| {
                if state.status_messages.is_empty() {
                    ui.label("Idle. Interact with Zenith to populate activity logs.");
                } else {
                    for message in state.status_messages.iter().rev() {
                        ui.label(RichText::new(message));
                    }
                }
            });
    }
}
