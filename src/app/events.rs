use uuid::Uuid;

use crate::ai::AiResponse;
use crate::project::{BuildRequest, BuildResult};
use crate::workspace::WorkspaceEvent;

#[derive(Debug)]
pub enum AppEvent {
    AiResponseReady {
        response: AiResponse,
    },
    AiRequestFailed {
        request_id: Uuid,
        message: String,
    },
    BuildFinished {
        result: BuildResult,
    },
    BuildFailed {
        request: BuildRequest,
        message: String,
    },
    Workspace(WorkspaceEvent),
}
