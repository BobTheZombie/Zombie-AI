use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

use crate::app::events::AppEvent;
use crate::project::language::Language;
use crate::tools::runtime::AppRuntime;
use crate::tools::shell::{run_command, CommandOutput, ShellCommand};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildTarget {
    pub name: String,
    pub program: String,
    pub args: Vec<String>,
}

impl BuildTarget {
    pub fn as_shell_command(&self, project_root: &Path) -> ShellCommand {
        ShellCommand::new(&self.program)
            .args(self.args.clone())
            .cwd(project_root.to_path_buf())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildRequest {
    pub id: Uuid,
    pub project_name: String,
    pub project_root: PathBuf,
    pub language: Language,
    pub target: BuildTarget,
}

impl BuildRequest {
    pub fn new(
        project_name: impl Into<String>,
        project_root: impl Into<PathBuf>,
        language: Language,
        target: BuildTarget,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            project_name: project_name.into(),
            project_root: project_root.into(),
            language,
            target,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildResult {
    pub request: BuildRequest,
    pub finished_at: DateTime<Utc>,
    pub output: CommandOutput,
}

impl BuildResult {
    pub fn success(&self) -> bool {
        self.output.success()
    }
}

pub struct BuildOrchestrator {
    runtime: AppRuntime,
}

impl BuildOrchestrator {
    pub fn new(runtime: AppRuntime) -> Self {
        Self { runtime }
    }

    pub fn runtime(&self) -> &AppRuntime {
        &self.runtime
    }

    pub fn queue_build(&self, request: BuildRequest, tx: UnboundedSender<AppEvent>) {
        self.runtime.spawn(async move {
            let command = request.target.as_shell_command(&request.project_root);
            let original_request = request.clone();
            let event = match run_command(command).await {
                Ok(output) => AppEvent::BuildFinished {
                    result: BuildResult {
                        request: original_request,
                        finished_at: Utc::now(),
                        output,
                    },
                },
                Err(error) => AppEvent::BuildFailed {
                    request,
                    message: error.to_string(),
                },
            };
            let _ = tx.send(event);
        });
    }
}
