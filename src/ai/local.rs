use std::sync::Arc;

use async_trait::async_trait;

use super::{
    AiActionPlan, AiBackend, AiInsight, AiMessage, AiRequest, AiRequestMode, AiResponse, AiRole,
};

#[derive(Default)]
pub struct LocalAiSimulator {
    system_prompt: Arc<str>,
}

impl LocalAiSimulator {
    pub fn new() -> Self {
        Self {
            system_prompt: Arc::from(
                "You are Zenith, an elite GPT-5 powered development co-pilot.",
            ),
        }
    }
}

#[async_trait]
impl AiBackend for LocalAiSimulator {
    async fn generate(&self, request: AiRequest) -> anyhow::Result<AiResponse> {
        let mut content = String::new();
        content.push_str(&format!(
            "✨ Zenith (mode: {}) is synthesizing a response...\n\n",
            request.mode
        ));
        content.push_str(&format!("Prompt:\n{}\n\n", request.prompt));
        if !request.context.is_empty() {
            content.push_str("Context summary:\n");
            for message in &request.context {
                content.push_str(&format!("- {:?}: {}\n", message.role, message.content));
            }
            content.push('\n');
        }
        content.push_str("Next actions:\n");
        content.push_str("1. Understand the developer intent.\n");
        content.push_str("2. Suggest code or reviews with inline reasoning.\n");
        content.push_str("3. Provide follow-up learning resources.\n");

        let mut response = AiResponse::new(&request, AiMessage::new(AiRole::Assistant, content));

        response.plan = Some(AiActionPlan {
            title: match request.mode {
                AiRequestMode::Coding => "Iterative coding plan".to_string(),
                AiRequestMode::Review => "Deep code review".to_string(),
                AiRequestMode::Learning => "Concept mastery".to_string(),
            },
            steps: vec![
                "Collect the latest context and requirements.".to_string(),
                "Synthesize code transformations across languages.".to_string(),
                "Verify compilation and testing strategy.".to_string(),
            ],
        });

        response.insights.push(AiInsight {
            summary: "Zenith can orchestrate toolchains for C/C++, Rust, Assembly, Python, and Bash targets.".to_string(),
            references: vec![
                "https://github.com/".to_string(),
                "https://doc.rust-lang.org/".to_string(),
            ],
        });

        Ok(response)
    }

    fn name(&self) -> &'static str {
        "Local GPT-5 Simulator"
    }
}
