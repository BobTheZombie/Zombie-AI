use eframe::egui::{self, RichText};

use crate::ai::AiRequest;
use crate::app::state::PromptState;

pub struct PromptPanel;

impl PromptPanel {
    pub fn ui(ui: &mut egui::Ui, state: &mut PromptState) -> Option<AiRequest> {
        ui.heading("Zenith GPT-5+ Co-Pilot");
        ui.separator();

        egui::ComboBox::from_label("Interaction mode")
            .selected_text(format!("{:?}", state.mode))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.mode, crate::ai::AiRequestMode::Coding, "Coding");
                ui.selectable_value(
                    &mut state.mode,
                    crate::ai::AiRequestMode::Review,
                    "Code Review",
                );
                ui.selectable_value(
                    &mut state.mode,
                    crate::ai::AiRequestMode::Learning,
                    "Learning",
                );
            });

        ui.add(
            egui::TextEdit::multiline(&mut state.input)
                .desired_rows(6)
                .hint_text("Describe what you want Zenith to create, review, or explain..."),
        );

        let mut pending_request: Option<AiRequest> = None;
        let send_enabled = !state.is_busy;
        if ui
            .add_enabled(send_enabled, egui::Button::new("Send to Zenith"))
            .clicked()
        {
            if let Some(request) = state.begin_request() {
                pending_request = Some(request);
            }
        }

        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            for entry in state.history.iter().rev() {
                ui.collapsing(RichText::new(&entry.request.prompt).strong(), |ui| {
                    ui.label(
                        RichText::new(format!("Sent at: {}", entry.started_at.format("%H:%M:%S")))
                            .italics(),
                    );
                    if let Some(response) = &entry.response {
                        ui.add_space(4.0);
                        ui.label(RichText::new(&response.output.content));
                        if let Some(plan) = &response.plan {
                            ui.add_space(8.0);
                            ui.label(RichText::new(format!("Plan: {}", plan.title)).strong());
                            for (idx, step) in plan.steps.iter().enumerate() {
                                ui.label(format!("{}. {}", idx + 1, step));
                            }
                        }
                        if !response.insights.is_empty() {
                            ui.add_space(8.0);
                            ui.label(RichText::new("Insights").strong());
                            for insight in &response.insights {
                                ui.label(format!("- {}", insight.summary));
                                for reference in &insight.references {
                                    ui.hyperlink(reference);
                                }
                            }
                        }
                    }
                    if let Some(error) = &entry.error {
                        ui.colored_label(egui::Color32::from_rgb(200, 40, 40), error);
                    }
                });
                ui.add_space(8.0);
            }
        });
        pending_request
    }
}
