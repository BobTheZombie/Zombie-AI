use std::collections::{HashMap, VecDeque};

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::ai::{AiMessage, AiRequest, AiRequestMode, AiResponse, AiRole};
use crate::app::events::AppEvent;
use crate::project::{BuildResult, ProjectMetadata};
use crate::workspace::{WorkspaceBuffer, WorkspaceEvent};

const MAX_HISTORY: usize = 20;
const MAX_BUILDS: usize = 10;

pub struct IdeState {
    pub prompt: PromptState,
    pub workspace_buffers: Vec<WorkspaceBuffer>,
    pub active_buffer: Option<Uuid>,
    pub builds: VecDeque<BuildResult>,
    pub status_messages: VecDeque<String>,
    pub active_project: Option<ProjectMetadata>,
    pub scratch_counter: usize,
    pub open_path_input: String,
}

impl IdeState {
    pub fn new() -> Self {
        Self {
            prompt: PromptState::new(),
            workspace_buffers: Vec::new(),
            active_buffer: None,
            builds: VecDeque::new(),
            status_messages: VecDeque::new(),
            active_project: None,
            scratch_counter: 0,
            open_path_input: String::new(),
        }
    }

    pub fn push_status(&mut self, message: impl Into<String>) {
        if self.status_messages.len() >= MAX_HISTORY {
            self.status_messages.pop_front();
        }
        self.status_messages.push_back(message.into());
    }

    pub fn handle_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::AiResponseReady { response } => {
                self.prompt.apply_response(response);
                self.push_status("AI response ready");
            }
            AppEvent::AiRequestFailed {
                request_id,
                message,
            } => {
                self.prompt.register_error(request_id, message.clone());
                self.push_status(format!("AI request failed: {}", message));
            }
            AppEvent::BuildFinished { result } => {
                if self.builds.len() >= MAX_BUILDS {
                    self.builds.pop_front();
                }
                self.push_status(if result.success() {
                    format!("Build succeeded for {}", result.request.project_name)
                } else {
                    format!("Build failed for {}", result.request.project_name)
                });
                self.builds.push_back(result);
            }
            AppEvent::BuildFailed { request, message } => {
                if self.builds.len() >= MAX_BUILDS {
                    self.builds.pop_front();
                }
                self.push_status(format!(
                    "Build failed for {}: {}",
                    request.project_name, message
                ));
            }
            AppEvent::Workspace(event) => self.apply_workspace_event(event),
        }
    }

    fn apply_workspace_event(&mut self, event: WorkspaceEvent) {
        match event {
            WorkspaceEvent::BufferOpened(buffer) => {
                self.active_buffer = Some(buffer.id);
                self.workspace_buffers
                    .retain(|existing| existing.id != buffer.id);
                self.workspace_buffers.push(buffer);
            }
            WorkspaceEvent::BufferUpdated(buffer) | WorkspaceEvent::BufferSaved(buffer) => {
                if let Some(existing) = self
                    .workspace_buffers
                    .iter_mut()
                    .find(|existing| existing.id == buffer.id)
                {
                    *existing = buffer;
                } else {
                    self.workspace_buffers.push(buffer);
                }
            }
        }
    }
}

pub struct PromptState {
    pub mode: AiRequestMode,
    pub input: String,
    pub history: Vec<PromptConversationEntry>,
    index: HashMap<Uuid, usize>,
    pub is_busy: bool,
}

impl PromptState {
    pub fn new() -> Self {
        Self {
            mode: AiRequestMode::Coding,
            input: String::new(),
            history: Vec::new(),
            index: HashMap::new(),
            is_busy: false,
        }
    }

    pub fn begin_request(&mut self) -> Option<AiRequest> {
        if self.input.trim().is_empty() {
            return None;
        }
        let prompt = self.input.trim().to_string();
        let context = self.build_context();
        let request = AiRequest::new(prompt, self.mode.clone(), context);
        self.register_request(request.clone());
        self.input.clear();
        self.is_busy = true;
        Some(request)
    }

    pub fn register_request(&mut self, request: AiRequest) {
        if self.history.len() >= MAX_HISTORY {
            if let Some(entry) = self.history.first() {
                self.index.remove(&entry.request.id);
            }
            self.history.remove(0);
        }
        let entry = PromptConversationEntry {
            request: request.clone(),
            response: None,
            error: None,
            started_at: Utc::now(),
            completed_at: None,
        };
        self.index.insert(request.id, self.history.len());
        self.history.push(entry);
    }

    pub fn apply_response(&mut self, response: AiResponse) {
        if let Some(position) = self.index.get(&response.request_id).copied() {
            if let Some(entry) = self.history.get_mut(position) {
                entry.response = Some(response);
                entry.error = None;
                entry.completed_at = Some(Utc::now());
            }
        }
        self.is_busy = false;
    }

    pub fn register_error(&mut self, request_id: Uuid, message: String) {
        if let Some(position) = self.index.get(&request_id).copied() {
            if let Some(entry) = self.history.get_mut(position) {
                entry.response = None;
                entry.error = Some(message);
                entry.completed_at = Some(Utc::now());
            }
        }
        self.is_busy = false;
    }

    fn build_context(&self) -> Vec<AiMessage> {
        let mut context = Vec::new();
        for entry in &self.history {
            context.push(AiMessage::new(AiRole::User, entry.request.prompt.clone()));
            if let Some(response) = &entry.response {
                context.push(response.output.clone());
            }
        }
        context
    }
}

pub struct PromptConversationEntry {
    pub request: AiRequest,
    pub response: Option<AiResponse>,
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}
