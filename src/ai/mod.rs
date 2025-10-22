pub mod local;

use std::fmt;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiMessage {
    pub role: AiRole,
    pub content: String,
    pub timestamp: DateTime<Utc>,
}

impl AiMessage {
    pub fn new(role: AiRole, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            timestamp: Utc::now(),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum AiRole {
    System,
    User,
    Assistant,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum AiRequestMode {
    Coding,
    Review,
    Learning,
}

impl fmt::Display for AiRequestMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AiRequestMode::Coding => write!(f, "coding"),
            AiRequestMode::Review => write!(f, "review"),
            AiRequestMode::Learning => write!(f, "learning"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiRequest {
    pub id: Uuid,
    pub mode: AiRequestMode,
    pub prompt: String,
    pub context: Vec<AiMessage>,
}

impl AiRequest {
    pub fn new(prompt: impl Into<String>, mode: AiRequestMode, context: Vec<AiMessage>) -> Self {
        Self {
            id: Uuid::new_v4(),
            mode,
            prompt: prompt.into(),
            context,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiActionPlan {
    pub title: String,
    pub steps: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiInsight {
    pub summary: String,
    pub references: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiResponse {
    pub request_id: Uuid,
    pub output: AiMessage,
    pub plan: Option<AiActionPlan>,
    pub insights: Vec<AiInsight>,
}

impl AiResponse {
    pub fn new(request: &AiRequest, output: AiMessage) -> Self {
        Self {
            request_id: request.id,
            output,
            plan: None,
            insights: Vec::new(),
        }
    }
}

#[async_trait]
pub trait AiBackend: Send + Sync {
    async fn generate(&self, request: AiRequest) -> anyhow::Result<AiResponse>;

    fn name(&self) -> &'static str;
}
