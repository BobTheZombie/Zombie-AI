pub mod components;
pub mod events;
pub mod services;
pub mod state;

use std::sync::Arc;

use components::{
    build::BuildPanel, prompt::PromptPanel, status::StatusPanel, workspace::WorkspacePanel,
};
use eframe::egui;
use events::AppEvent;
use state::IdeState;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use crate::ai::AiRequest;
use crate::project::{BuildRequest, BuildTarget, Language};
use crate::workspace::WorkspaceEvent;

pub struct ZenithIdeApp {
    services: Arc<services::AppServices>,
    state: IdeState,
    event_tx: UnboundedSender<AppEvent>,
    event_rx: UnboundedReceiver<AppEvent>,
}

impl ZenithIdeApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, services: Arc<services::AppServices>) -> Self {
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        let mut state = IdeState::new();

        if let Ok(current_dir) = std::env::current_dir() {
            if let Ok(project) = services.projects.open_project(current_dir) {
                state.active_project = Some(project.clone());
                state.push_status(format!("Project loaded: {}", project.display_name()));
            }
        }

        if let Ok(buffer) = services.workspace.open("README.md") {
            state.handle_event(AppEvent::Workspace(WorkspaceEvent::BufferOpened(buffer)));
        }

        Self {
            services,
            state,
            event_tx,
            event_rx,
        }
    }

    fn poll_events(&mut self) {
        while let Ok(event) = self.event_rx.try_recv() {
            self.state.handle_event(event);
        }
    }

    fn spawn_ai_request(&self, request: AiRequest) {
        let tx = self.event_tx.clone();
        let runtime = self.services.runtime.clone();
        let backend = Arc::clone(&self.services.ai);
        runtime.spawn(async move {
            let event = match backend.generate(request.clone()).await {
                Ok(response) => AppEvent::AiResponseReady { response },
                Err(error) => AppEvent::AiRequestFailed {
                    request_id: request.id,
                    message: error.to_string(),
                },
            };
            let _ = tx.send(event);
        });
    }

    fn queue_build(&mut self) {
        let Some(project) = self
            .state
            .active_project
            .clone()
            .or_else(|| self.services.projects.active_project())
        else {
            self.state
                .push_status("No active project. Open a project to build.");
            return;
        };

        let language = project.languages.first().cloned().unwrap_or(Language::Rust);
        let target = default_build_target(&language);
        let request = BuildRequest::new(&project.name, project.root.clone(), language, target);
        let tx = self.event_tx.clone();
        self.services.build.queue_build(request, tx);
        self.state
            .push_status("Build requested. Monitoring outputs...");
    }
}

impl eframe::App for ZenithIdeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_events();

        egui::TopBottomPanel::top("zenith-top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Zenith IDE — GPT-5 Powered");
                if let Some(project) = &self.state.active_project {
                    ui.label(format!("Active project: {}", project.display_name()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("AI engine: {}", self.services.ai.name()));
                });
            });
        });

        egui::SidePanel::left("zenith-workspace")
            .resizable(true)
            .default_width(320.0)
            .show(ctx, |ui| {
                WorkspacePanel::ui(ui, &mut self.state, &self.services.workspace);
            });

        egui::SidePanel::right("zenith-build")
            .resizable(true)
            .default_width(320.0)
            .show(ctx, |ui| {
                let build_requested = BuildPanel::ui(ui, &mut self.state);
                if build_requested {
                    self.queue_build();
                }
                ui.separator();
                StatusPanel::ui(ui, &mut self.state);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(request) = PromptPanel::ui(ui, &mut self.state.prompt) {
                self.state.push_status(format!(
                    "Dispatching {} request to {}",
                    request.mode,
                    self.services.ai.name()
                ));
                self.spawn_ai_request(request);
            }
        });

        ctx.request_repaint();
    }
}

fn default_build_target(language: &Language) -> BuildTarget {
    match language {
        Language::C => BuildTarget {
            name: "gcc build".to_string(),
            program: "gcc".to_string(),
            args: vec!["main.c".to_string(), "-o".to_string(), "a.out".to_string()],
        },
        Language::Cpp => BuildTarget {
            name: "g++ build".to_string(),
            program: "g++".to_string(),
            args: vec![
                "main.cpp".to_string(),
                "-std=c++20".to_string(),
                "-O2".to_string(),
                "-o".to_string(),
                "a.out".to_string(),
            ],
        },
        Language::Rust => BuildTarget {
            name: "cargo build".to_string(),
            program: "cargo".to_string(),
            args: vec!["build".to_string()],
        },
        Language::Assembly => BuildTarget {
            name: "nasm assemble".to_string(),
            program: "nasm".to_string(),
            args: vec![
                "-felf64".to_string(),
                "main.asm".to_string(),
                "-o".to_string(),
                "main.o".to_string(),
            ],
        },
        Language::Python => BuildTarget {
            name: "python check".to_string(),
            program: "python".to_string(),
            args: vec![
                "-m".to_string(),
                "py_compile".to_string(),
                "main.py".to_string(),
            ],
        },
        Language::Bash => BuildTarget {
            name: "shell lint".to_string(),
            program: "bash".to_string(),
            args: vec!["-n".to_string(), "script.sh".to_string()],
        },
        Language::Other(name) => BuildTarget {
            name: format!("custom build ({})", name),
            program: "make".to_string(),
            args: vec![],
        },
    }
}
