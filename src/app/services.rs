use std::sync::Arc;

use crate::ai::{local::LocalAiSimulator, AiBackend};
use crate::project::{BuildOrchestrator, ProjectManager};
use crate::tools::runtime::AppRuntime;
use crate::workspace::WorkspaceService;

pub struct AppServices {
    pub runtime: AppRuntime,
    pub ai: Arc<dyn AiBackend>,
    pub projects: Arc<ProjectManager>,
    pub build: Arc<BuildOrchestrator>,
    pub workspace: Arc<WorkspaceService>,
}

impl AppServices {
    pub fn bootstrap(runtime: AppRuntime) -> Self {
        let workspace = Arc::new(WorkspaceService::new());
        let projects = Arc::new(ProjectManager::new());
        let build = Arc::new(BuildOrchestrator::new(runtime.clone()));
        let ai: Arc<dyn AiBackend> = Arc::new(LocalAiSimulator::new());
        Self {
            runtime,
            ai,
            projects,
            build,
            workspace,
        }
    }
}
