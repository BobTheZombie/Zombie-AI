use eframe::egui::{self, RichText};

use crate::app::state::IdeState;

pub struct BuildPanel;

impl BuildPanel {
    pub fn ui(ui: &mut egui::Ui, state: &mut IdeState) -> bool {
        ui.heading("Build & Deployment Console");
        let mut build_triggered = false;
        ui.horizontal(|ui| {
            if ui.button("Build Active Project").clicked() {
                build_triggered = true;
            }
            ui.label("Zenith orchestrates toolchains across native and custom targets.");
        });

        ui.separator();
        ui.label(RichText::new("Recent builds").strong());
        egui::ScrollArea::vertical()
            .max_height(180.0)
            .show(ui, |ui| {
                if state.builds.is_empty() {
                    ui.label("No builds yet. Initiate a build to see telemetry.");
                } else {
                    for result in state.builds.iter().rev() {
                        let status = if result.success() { "✅" } else { "❌" };
                        ui.collapsing(
                            format!(
                                "{} {} @ {}",
                                status,
                                result.request.project_name,
                                result.finished_at.format("%H:%M:%S")
                            ),
                            |ui| {
                                ui.label(format!("Target: {}", result.request.target.name));
                                ui.label(format!(
                                    "Command: {} {}",
                                    result.request.target.program,
                                    result.request.target.args.join(" ")
                                ));
                                if !result.output.stdout.is_empty() {
                                    ui.label(RichText::new("stdout").strong());
                                    ui.code(&result.output.stdout);
                                }
                                if !result.output.stderr.is_empty() {
                                    ui.label(RichText::new("stderr").strong());
                                    ui.code(&result.output.stderr);
                                }
                            },
                        );
                    }
                }
            });

        build_triggered
    }
}
