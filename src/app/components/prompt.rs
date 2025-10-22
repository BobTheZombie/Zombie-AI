use eframe::egui::{self, RichText};

use crate::ai::AiRequest;
use crate::app::state::PromptState;

const FULL_STACK_BLUEPRINT: &str = r#"Build a production-ready SaaS web application called "LaunchPad" that helps founders track product-market fit.
Project goals:
- Multi-tenant authentication with admin, founder, and advisor roles.
- Analytics dashboard sourced from a REST + WebSocket backend.
- Billing integration using Stripe with monthly and annual plans.
- Automated onboarding checklist with progress tracking and notifications.

Deliverables Zenith should produce:
- Proposed architecture diagram covering React front-end, Rust (Axum) API, PostgreSQL, and async workers.
- Recommended repository layout, critical modules, and contracts between services.
- Key implementation steps with code snippets for entry points, database models, and API handlers.
- Testing and CI strategy, plus deployment guidance for Docker + Fly.io.
"#;

const MOBILE_APP_BLUEPRINT: &str = r#"Design a cross-platform mobile companion app named "FieldOps" for on-site technicians.
Functional requirements:
- Offline-first data capture with background sync when connectivity returns.
- Map view with technician routes and job detail overlays.
- Secure login with SSO (Azure AD) and granular role permissions.
- Push notifications for urgent dispatches and schedule updates.

Guidance requested:
- Flutter architecture plan (state management, data layer, caching) and folder structure.
- API contract expectations for coordinating with an existing Go backend.
- Critical widgets/screens to implement first with example code stubs.
- Testing pyramid and release checklist for the app stores.
"#;

const DATA_PLATFORM_BLUEPRINT: &str = r#"Help me build a data ingestion and analytics platform named "Northstar BI".
Key capabilities:
- Stream customer events from Kafka into a scalable warehouse.
- Orchestrate nightly dbt transformations with data quality enforcement.
- Serve metrics through a FastAPI service consumed by a React dashboard.
- Implement role-based access control and lineage visibility for stakeholders.

What I need from Zenith:
- End-to-end architecture, including infrastructure components and observability.
- Breakdown of Python/SQL packages, folder layout, and reusable utilities.
- Stepwise implementation roadmap with testing and deployment hooks.
- Suggestions for monitoring, alerting, and cost optimization.
"#;

pub struct PromptPanel;

impl PromptPanel {
    pub fn ui(ui: &mut egui::Ui, state: &mut PromptState) -> Option<AiRequest> {
        ui.heading("Zenith GPT-5+ Co-Pilot");
        ui.separator();

        egui::CollapsingHeader::new("Prompt blueprints for real apps")
            .default_open(false)
            .show(ui, |ui| {
                ui.label(
                    "Start from a curated specification and tweak the details for your product.",
                );
                ui.horizontal(|ui| {
                    if ui.button("Full-stack SaaS starter").clicked() {
                        state.input = FULL_STACK_BLUEPRINT.to_string();
                        state.mode = crate::ai::AiRequestMode::Coding;
                    }
                    if ui.button("Mobile field ops app").clicked() {
                        state.input = MOBILE_APP_BLUEPRINT.to_string();
                        state.mode = crate::ai::AiRequestMode::Coding;
                    }
                    if ui.button("Data platform rollout").clicked() {
                        state.input = DATA_PLATFORM_BLUEPRINT.to_string();
                        state.mode = crate::ai::AiRequestMode::Coding;
                    }
                });
            });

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
