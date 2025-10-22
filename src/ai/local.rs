use std::collections::HashSet;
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
        let analysis = PromptAnalysis::new(&request);
        let plan = analysis.build_plan();
        let content = analysis.compose_response(&plan, &self.system_prompt);
        let insights = analysis.collect_insights();

        let mut response = AiResponse::new(&request, AiMessage::new(AiRole::Assistant, content));
        response.plan = Some(plan);
        response.insights = insights;

        Ok(response)
    }

    fn name(&self) -> &'static str {
        "Local GPT-5 Simulator"
    }
}

#[derive(Clone, Copy)]
struct LanguageProfile {
    name: &'static str,
    keywords: &'static [&'static str],
    summary: &'static str,
    quickstart_commands: &'static [&'static str],
    test_commands: &'static [&'static str],
    docs: &'static [&'static str],
    architecture_notes: &'static [&'static str],
    recommended_tools: &'static [&'static str],
}

impl LanguageProfile {
    fn quickstart_summary(&self) -> Option<String> {
        if self.quickstart_commands.is_empty() {
            None
        } else {
            Some(self.quickstart_commands.join(" && "))
        }
    }

    fn test_summary(&self) -> Option<String> {
        if self.test_commands.is_empty() {
            None
        } else {
            Some(self.test_commands.join(" && "))
        }
    }

    fn tools_summary(&self) -> Option<String> {
        if self.recommended_tools.is_empty() {
            None
        } else {
            Some(self.recommended_tools.join(", "))
        }
    }
}

const LANGUAGE_PROFILES: &[LanguageProfile] = &[
    LanguageProfile {
        name: "Rust",
        keywords: &["rust", "cargo", "tokio", "actix", "rocket", ".rs", "tauri"],
        summary: "Memory-safe systems language suited for backends, tooling, and high-performance desktop apps.",
        quickstart_commands: &["cargo new app", "cd app"],
        test_commands: &["cargo fmt -- --check", "cargo clippy -- -D warnings", "cargo test"],
        docs: &["https://doc.rust-lang.org/book/", "https://tokio.rs/tokio/tutorial"],
        architecture_notes: &[
            "Use src/main.rs for executable entrypoints and src/lib.rs for reusable modules",
            "Group features into modules to leverage Rust's visibility system",
            "Prefer async runtimes like Tokio for IO-bound services",
        ],
        recommended_tools: &["Tokio", "Serde", "thiserror", "Tauri"],
    },
    LanguageProfile {
        name: "Python",
        keywords: &["python", "fastapi", "django", "pandas", "notebook", ".py"],
        summary: "Expressive language ideal for rapid API development, data workflows, and automation.",
        quickstart_commands: &["python -m venv .venv", "source .venv/bin/activate", "pip install fastapi uvicorn"],
        test_commands: &["ruff --fix .", "pytest"],
        docs: &["https://docs.python.org/3/", "https://fastapi.tiangolo.com/"],
        architecture_notes: &[
            "Structure apps as packages with __init__.py to expose modules",
            "Separate routers, schemas, and services for maintainable FastAPI projects",
            "Use pydantic models to validate request/response payloads",
        ],
        recommended_tools: &["FastAPI", "Pydantic", "SQLModel", "Poetry"],
    },
    LanguageProfile {
        name: "TypeScript + React",
        keywords: &["typescript", "react", "tsx", "next.js", "frontend", "vite", "tailwind"],
        summary: "Typed front-end stack for building reactive, scalable web interfaces.",
        quickstart_commands: &[
            "npm create vite@latest web -- --template react-ts",
            "cd web",
            "npm install",
        ],
        test_commands: &["npm run lint", "npm run test"],
        docs: &["https://react.dev/learn", "https://www.typescriptlang.org/docs/"],
        architecture_notes: &[
            "Keep UI primitives in src/components and feature flows in src/features",
            "Centralize API access in src/services with strongly typed clients",
            "Configure routing (React Router or Next.js) early to define screens",
        ],
        recommended_tools: &["Vite", "React Router", "TanStack Query", "Tailwind CSS"],
    },
    LanguageProfile {
        name: "Go",
        keywords: &["golang", "go ", ".go", "gin", "fiber", "cobra"],
        summary: "Compiled language designed for network services, CLIs, and concurrent backends.",
        quickstart_commands: &["go mod init app", "go run main.go"],
        test_commands: &["go fmt ./...", "go test ./..."],
        docs: &["https://go.dev/doc/", "https://go.dev/doc/effective_go"],
        architecture_notes: &[
            "Place binaries in cmd/ and shared packages in internal/",
            "Use context.Context for request-scoped cancellation",
            "Keep handlers thin by delegating to domain services",
        ],
        recommended_tools: &["Gin", "Cobra", "Gorm", "Wire"],
    },
    LanguageProfile {
        name: "C# / .NET",
        keywords: &["c#", ".net", "asp.net", "blazor", "dotnet"],
        summary: "Modern, strongly-typed platform for web, desktop, and cloud services.",
        quickstart_commands: &["dotnet new webapi -n Api", "cd Api"],
        test_commands: &["dotnet test"],
        docs: &["https://learn.microsoft.com/dotnet/", "https://learn.microsoft.com/aspnet/core/"],
        architecture_notes: &[
            "Adopt layered architecture: Api/ (presentation), Application/, Infrastructure/",
            "Register services and configuration in Program.cs and appsettings.json",
            "Use records and nullable reference types to model DTOs",
        ],
        recommended_tools: &["Entity Framework Core", "xUnit", "Serilog", "MediatR"],
    },
    LanguageProfile {
        name: "Flutter (Dart)",
        keywords: &["flutter", "dart", "widget", "mobile"],
        summary: "Cross-platform UI toolkit for native-quality mobile and desktop apps.",
        quickstart_commands: &["flutter create mobile_app", "cd mobile_app"],
        test_commands: &["flutter analyze", "flutter test"],
        docs: &["https://docs.flutter.dev/", "https://dart.dev/guides"],
        architecture_notes: &[
            "Organize widgets under lib/ with clear folder by feature",
            "Adopt a state management approach (Provider, Riverpod, Bloc)",
            "Keep platform channels isolated behind repository abstractions",
        ],
        recommended_tools: &["Riverpod", "Freezed", "Flutter DevTools"],
    },
];

#[derive(Clone, Copy)]
enum BuildIntent {
    BuildApp,
    EnhanceApp,
    FixBug,
    Research,
}

impl BuildIntent {
    fn describe(&self) -> &'static str {
        match self {
            BuildIntent::BuildApp => "Design and implement a production-ready application",
            BuildIntent::EnhanceApp => "Expand an existing codebase with new capabilities",
            BuildIntent::FixBug => "Diagnose defects and harden reliability",
            BuildIntent::Research => "Deepen understanding with targeted study and prototypes",
        }
    }
}

struct PromptAnalysis {
    prompt: String,
    mode: AiRequestMode,
    languages: Vec<LanguageProfile>,
    features: Vec<String>,
    keywords: Vec<String>,
    context_summary: Vec<String>,
    intent: BuildIntent,
}

impl PromptAnalysis {
    fn new(request: &AiRequest) -> Self {
        let languages = detect_languages(&request.prompt, &request.context);
        let features = extract_features(&request.prompt);
        let keywords = extract_keywords(&request.prompt);
        let context_summary = summarize_context(&request.context);
        let intent = infer_intent(&request.prompt, request.mode);

        Self {
            prompt: request.prompt.clone(),
            mode: request.mode,
            languages,
            features,
            keywords,
            context_summary,
            intent,
        }
    }

    fn build_plan(&self) -> AiActionPlan {
        match self.mode {
            AiRequestMode::Coding => AiActionPlan {
                title: format!("{} — {}", self.stack_label(), self.intent.describe()),
                steps: self.coding_plan_steps(),
            },
            AiRequestMode::Review => AiActionPlan {
                title: format!("{} review checklist", self.stack_label()),
                steps: self.review_plan_steps(),
            },
            AiRequestMode::Learning => AiActionPlan {
                title: format!("{} learning itinerary", self.stack_label()),
                steps: self.learning_plan_steps(),
            },
        }
    }

    fn compose_response(&self, plan: &AiActionPlan, identity: &str) -> String {
        let mut content = String::new();
        content.push_str(&format!(
            "### Zenith mission briefing\nMode: {:?}\n\n",
            self.mode
        ));
        content.push_str(&format!("{}\n\n", identity));
        content.push_str("**Objective**\n");
        content.push_str(&format!("{}\n\n", self.objective_summary()));

        if !self.context_summary.is_empty() {
            content.push_str("### Recent context\n");
            for entry in &self.context_summary {
                content.push_str(&format!("- {}\n", entry));
            }
            content.push('\n');
        }

        if !self.languages.is_empty() {
            content.push_str("### Recommended stack\n");
            for language in &self.languages {
                content.push_str(&format!("- {} — {}\n", language.name, language.summary));
                if let Some(tools) = language.tools_summary() {
                    content.push_str(&format!("  - Ecosystem: {}\n", tools));
                }
            }
            content.push('\n');
        } else {
            content.push_str("### Recommended stack\n- Share language and framework preferences for a sharper plan.\n\n");
        }

        let backlog = self.feature_backlog();
        if !backlog.is_empty() {
            content.push_str("### Feature/backlog focus\n");
            for feature in backlog.iter().take(6) {
                content.push_str(&format!("- {}\n", feature));
            }
            content.push('\n');
        }

        content.push_str(&format!("### Action plan — {}\n", plan.title));
        for (idx, step) in plan.steps.iter().enumerate() {
            content.push_str(&format!("{}. {}\n", idx + 1, step));
        }
        content.push('\n');

        let commands = self.suggested_commands();
        if !commands.is_empty() {
            content.push_str("### Suggested commands\n");
            for command in commands {
                content.push_str(&format!("- `{}`\n", command));
            }
            content.push('\n');
        }

        let architecture_notes = self.architecture_notes();
        if !architecture_notes.is_empty() {
            content.push_str("### Architecture notes\n");
            for note in architecture_notes.iter().take(6) {
                content.push_str(&format!("- {}\n", note));
            }
            content.push('\n');
        }

        content.push_str("Ready to dive deeper into implementation details or generate code scaffolding when you are.");
        content
    }

    fn collect_insights(&self) -> Vec<AiInsight> {
        let mut insights: Vec<AiInsight> = self
            .languages
            .iter()
            .map(|language| AiInsight {
                summary: format!("{}: {}", language.name, language.summary),
                references: language.docs.iter().map(|doc| doc.to_string()).collect(),
            })
            .collect();

        if self.languages.len() > 1 {
            insights.push(AiInsight {
                summary: format!(
                    "Coordinate contracts between {} services early to de-risk integration.",
                    self.stack_label()
                ),
                references: vec!["https://martinfowler.com/articles/microservices.html".to_string()],
            });
        }

        if insights.is_empty() {
            insights.push(AiInsight {
                summary:
                    "Outline architecture, implementation, testing, and deployment steps before coding.".to_string(),
                references: vec!["https://12factor.net/".to_string()],
            });
        }

        insights
    }

    fn coding_plan_steps(&self) -> Vec<String> {
        let mut steps = Vec::new();
        steps.push(format!(
            "Clarify desired outcome: {}",
            self.objective_summary()
        ));

        if let Some(language) = self.primary_language() {
            if let Some(cmd) = language.quickstart_summary() {
                steps.push(format!(
                    "Bootstrap {} workspace with `{}`.",
                    language.name, cmd
                ));
            }
        }

        let architecture = self.architecture_notes();
        if !architecture.is_empty() {
            steps.push(format!(
                "Draft architecture guardrails: {}",
                architecture.join(" | ")
            ));
        }

        for feature in self.feature_backlog().into_iter().take(4) {
            steps.push(format!("Implement feature: {}", feature));
        }

        if let Some(language) = self.primary_language() {
            if let Some(tests) = language.test_summary() {
                steps.push(format!("Quality gates: {}", tests));
            }
        }

        steps.push("Schedule demo and collect user feedback.".to_string());
        dedup_strings(steps)
    }

    fn review_plan_steps(&self) -> Vec<String> {
        let mut steps = Vec::new();
        steps.push(format!(
            "Establish review scope: {}",
            self.objective_summary()
        ));
        steps.push(
            "Sync to the latest branch, install dependencies, and execute the test suite."
                .to_string(),
        );

        if let Some(language) = self.primary_language() {
            steps.push(format!(
                "Check {} code style, safety guarantees, and architectural conventions.",
                language.name
            ));
        }

        steps.push(
            "Annotate potential bugs, missing edge cases, or documentation gaps.".to_string(),
        );
        steps.push("Summarize findings with actionable remediation steps and owners.".to_string());
        dedup_strings(steps)
    }

    fn learning_plan_steps(&self) -> Vec<String> {
        let mut steps = Vec::new();
        steps.push(format!(
            "Define learning goals: {}",
            self.objective_summary()
        ));

        if let Some(language) = self.primary_language() {
            let docs = language.docs.join(" → ");
            steps.push(format!(
                "Study {} fundamentals via {}.",
                language.name, docs
            ));
        } else if !self.keywords.is_empty() {
            steps.push(format!(
                "Research core topics: {}",
                self.keywords.join(", ")
            ));
        }

        steps.push("Build a small prototype that exercises the main concepts.".to_string());
        steps.push("Document takeaways and open questions for follow-up sessions.".to_string());
        dedup_strings(steps)
    }

    fn objective_summary(&self) -> String {
        if self.prompt.trim().is_empty() {
            return "No prompt provided yet. Describe the target users, critical features, and constraints.".to_string();
        }

        if !self.features.is_empty() {
            let focus = self
                .features
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("; ");
            return format!("{} — focus on {}", self.intent.describe(), focus);
        }

        if !self.keywords.is_empty() {
            return format!(
                "{} — focus on {}",
                self.intent.describe(),
                self.keywords.join(", ")
            );
        }

        snippet(&self.prompt, 180)
    }

    fn feature_backlog(&self) -> Vec<String> {
        if !self.features.is_empty() {
            self.features.clone()
        } else {
            self.keywords.clone()
        }
    }

    fn suggested_commands(&self) -> Vec<String> {
        let mut commands = Vec::new();
        for language in self.languages.iter().take(2) {
            for command in language.quickstart_commands {
                commands.push(command.to_string());
            }
            for command in language.test_commands {
                commands.push(command.to_string());
            }
        }
        dedup_strings(commands)
    }

    fn architecture_notes(&self) -> Vec<String> {
        let mut notes = Vec::new();
        for language in &self.languages {
            for note in language.architecture_notes {
                let entry = note.to_string();
                if !notes.iter().any(|existing| existing == &entry) {
                    notes.push(entry);
                }
            }
        }
        notes
    }

    fn stack_label(&self) -> String {
        if self.languages.is_empty() {
            "General engineering".to_string()
        } else {
            self.languages
                .iter()
                .map(|language| language.name)
                .collect::<Vec<_>>()
                .join(" + ")
        }
    }

    fn primary_language(&self) -> Option<&LanguageProfile> {
        self.languages.first()
    }
}

const STOP_WORDS: &[&str] = &[
    "with",
    "this",
    "that",
    "have",
    "from",
    "your",
    "into",
    "will",
    "need",
    "like",
    "also",
    "make",
    "project",
    "build",
    "code",
    "app",
    "application",
    "feature",
    "users",
    "should",
    "allow",
    "must",
    "such",
    "each",
    "other",
    "design",
    "using",
    "about",
];

fn detect_languages(prompt: &str, context: &[AiMessage]) -> Vec<LanguageProfile> {
    let mut corpus = prompt.to_lowercase();
    for message in context {
        corpus.push(' ');
        corpus.push_str(&message.content.to_lowercase());
    }

    let mut matches: Vec<(LanguageProfile, usize)> = LANGUAGE_PROFILES
        .iter()
        .map(|profile| {
            let score = profile
                .keywords
                .iter()
                .filter(|keyword| corpus.contains(&keyword.to_lowercase()))
                .count();
            (*profile, score)
        })
        .filter(|(_, score)| *score > 0)
        .collect();

    matches.sort_by(|a, b| b.1.cmp(&a.1));
    matches.into_iter().map(|(profile, _)| profile).collect()
}

fn extract_features(prompt: &str) -> Vec<String> {
    let mut features = Vec::new();
    for line in prompt.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let normalized = trimmed
            .trim_start_matches(|c: char| c == '-' || c == '*' || c == '•' || c.is_ascii_digit())
            .trim_start_matches(|c: char| c == '.' || c == ')' || c == ' ')
            .trim();
        if normalized.is_empty() {
            continue;
        }
        let lower = normalized.to_lowercase();
        let looks_like_feature = lower.contains("should")
            || lower.contains("must")
            || lower.contains("needs to")
            || lower.contains("allow")
            || lower.contains("let users")
            || trimmed.starts_with('-')
            || trimmed.starts_with('*');
        if looks_like_feature {
            let feature = capitalize_sentence(normalized);
            if !features.contains(&feature) {
                features.push(feature);
            }
        }
    }

    if features.is_empty() {
        let sentences = prompt
            .split(|c| c == '.' || c == '!' || c == '?')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();
        for sentence in sentences.into_iter().take(3) {
            let feature = capitalize_sentence(sentence);
            if !features.contains(&feature) {
                features.push(feature);
            }
        }
    }

    features.truncate(6);
    features
}

fn extract_keywords(prompt: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut keywords = Vec::new();
    for token in prompt.split(|c: char| !c.is_alphanumeric()) {
        if token.is_empty() {
            continue;
        }
        let lower = token.to_lowercase();
        if lower.len() < 4 {
            continue;
        }
        if STOP_WORDS.contains(&lower.as_str()) {
            continue;
        }
        if seen.insert(lower.clone()) {
            keywords.push(capitalize_sentence(&lower));
        }
    }
    keywords.truncate(8);
    keywords
}

fn summarize_context(context: &[AiMessage]) -> Vec<String> {
    context
        .iter()
        .rev()
        .take(3)
        .map(|message| {
            format!(
                "{}: {}",
                format_role(message.role),
                snippet(&message.content, 120)
            )
        })
        .collect()
}

fn infer_intent(prompt: &str, mode: AiRequestMode) -> BuildIntent {
    if matches!(mode, AiRequestMode::Learning) {
        return BuildIntent::Research;
    }

    let lower = prompt.to_lowercase();
    if lower.contains("bug") || lower.contains("issue") || lower.contains("error") {
        BuildIntent::FixBug
    } else if lower.contains("refactor")
        || lower.contains("optimiz")
        || lower.contains("improve")
        || lower.contains("enhance")
    {
        BuildIntent::EnhanceApp
    } else if lower.contains("learn") || lower.contains("study") {
        BuildIntent::Research
    } else {
        BuildIntent::BuildApp
    }
}

fn format_role(role: AiRole) -> &'static str {
    match role {
        AiRole::System => "system",
        AiRole::User => "user",
        AiRole::Assistant => "assistant",
    }
}

fn snippet(text: &str, max: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max {
        trimmed.to_string()
    } else {
        let mut truncated: String = trimmed.chars().take(max).collect();
        truncated.push('…');
        truncated
    }
}

fn capitalize_sentence(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let mut result = first.to_uppercase().to_string();
            result.push_str(chars.as_str());
            result
        }
        None => String::new(),
    }
}

fn dedup_strings(items: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut deduped = Vec::new();
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        let owned = trimmed.to_string();
        if seen.insert(owned.clone()) {
            deduped.push(owned);
        }
    }
    deduped
}
