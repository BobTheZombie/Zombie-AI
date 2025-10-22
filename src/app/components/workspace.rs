use eframe::egui::{self, RichText};

use crate::app::events::AppEvent;
use crate::app::state::IdeState;
use crate::project::Language;
use crate::workspace::{WorkspaceEvent, WorkspaceService};

pub struct WorkspacePanel;

impl WorkspacePanel {
    pub fn ui(ui: &mut egui::Ui, state: &mut IdeState, workspace: &WorkspaceService) {
        state.workspace_buffers = workspace.buffers();
        if let Some(active) = workspace.active_buffer() {
            state.active_buffer = Some(active.id);
        }

        ui.heading("Workspace Navigator");
        ui.horizontal(|ui| {
            if ui.button("Refresh").clicked() {
                state.workspace_buffers = workspace.buffers();
            }
            if ui.button("New Rust Scratch").clicked() {
                state.scratch_counter += 1;
                let name = format!("scratch-{}.rs", state.scratch_counter);
                let buffer = workspace.create_virtual_file(name, Language::Rust);
                state.handle_event(AppEvent::Workspace(WorkspaceEvent::BufferOpened(buffer)));
            }
            if ui.button("New Python Scratch").clicked() {
                state.scratch_counter += 1;
                let name = format!("notebook-{}.py", state.scratch_counter);
                let buffer = workspace.create_virtual_file(name, Language::Python);
                state.handle_event(AppEvent::Workspace(WorkspaceEvent::BufferOpened(buffer)));
            }
        });

        ui.horizontal(|ui| {
            ui.label("Open file path");
            let open_response = ui.text_edit_singleline(&mut state.open_path_input);
            if ui.button("Open").clicked()
                || (open_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                if !state.open_path_input.trim().is_empty() {
                    match workspace.open(state.open_path_input.trim()) {
                        Ok(buffer) => {
                            state.handle_event(AppEvent::Workspace(WorkspaceEvent::BufferOpened(
                                buffer,
                            )));
                            state.open_path_input.clear();
                        }
                        Err(error) => state.push_status(format!("Failed to open file: {}", error)),
                    }
                }
            }
        });

        ui.separator();
        ui.columns(2, |columns| {
            columns[0].vertical(|ui| {
                ui.label(RichText::new("Open Buffers").strong());
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for buffer in &state.workspace_buffers {
                        let label = if Some(buffer.id) == state.active_buffer {
                            RichText::new(buffer.title()).strong()
                        } else {
                            RichText::new(buffer.title())
                        };
                        if ui
                            .selectable_label(Some(buffer.id) == state.active_buffer, label)
                            .clicked()
                        {
                            state.active_buffer = Some(buffer.id);
                            workspace.set_active_buffer(buffer.id);
                        }
                        ui.label(format!(
                            "{:?} | updated {}",
                            buffer.language,
                            buffer.last_modified.format("%H:%M:%S")
                        ));
                        ui.add_space(4.0);
                    }
                });
            });

            columns[1].vertical(|ui| {
                if let Some(active_id) = state.active_buffer {
                    if let Some(buffer) = state
                        .workspace_buffers
                        .iter()
                        .find(|buffer| buffer.id == active_id)
                        .cloned()
                    {
                        ui.heading(RichText::new(buffer.title()).strong());
                        ui.add_space(4.0);
                        let mut content = buffer.content.clone();
                        let response = ui.add(
                            egui::TextEdit::multiline(&mut content)
                                .font(egui::TextStyle::Monospace)
                                .desired_rows(24)
                                .lock_focus(true)
                                .code_editor(),
                        );
                        if response.changed() {
                            if let Some(updated) =
                                workspace.update_content(buffer.id, content.clone())
                            {
                                state.handle_event(AppEvent::Workspace(
                                    WorkspaceEvent::BufferUpdated(updated),
                                ));
                            }
                        }
                        ui.add_space(8.0);
                        if ui.button("Save").clicked() {
                            match workspace.save(buffer.id) {
                                Ok(updated) => state.handle_event(AppEvent::Workspace(
                                    WorkspaceEvent::BufferSaved(updated),
                                )),
                                Err(error) => state.push_status(format!("Save failed: {}", error)),
                            }
                        }
                    } else {
                        ui.label("Select a buffer to begin editing");
                    }
                } else {
                    ui.label("No buffer selected");
                }
            });
        });
    }
}
