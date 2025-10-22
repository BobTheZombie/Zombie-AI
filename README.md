# Zenith IDE (GPT-5 powered)

Zenith IDE is a next-generation Linux-first development environment built in Rust. It combines a modern `egui` powered workspace with an extensible GPT-5 style co-pilot that accelerates coding, reviews, compilation, deployment, and on-demand learning across multiple languages (C, C++, Rust, Assembly, Python, and Bash).

## Highlights

- **Embedded AI copilot** – The "Zenith" assistant keeps rich conversation history, generates plans, surfaces insights, and is ready for coding, code review, or learning dialogues.
- **Multi-language workspaces** – Open existing files or spawn scratch buffers for supported languages with one click.
- **Build orchestration** – Queue builds for the active project; results stream back into the UI with stdout/stderr capture and status telemetry.
- **Async architecture** – A shared Tokio runtime powers AI calls, file IO, and build execution without blocking the GUI.
- **Extensible services layer** – Clearly separated services for AI, projects, workspace management, and shell tooling make it easy to add new providers and deployment targets.

## Project layout

```
src/
├── main.rs               # Application entry point and native window bootstrap
├── app/                  # UI, state management, services, and event bus
├── ai/                   # AI abstractions and the local GPT-5 style simulator
├── project/              # Project discovery, language metadata, build orchestration
├── workspace/            # Buffer management and persistence helpers
└── tools/                # Logging, runtime, and shell utilities
```

## Running the IDE

```bash
cargo run
```

The first launch auto-loads the repository README into the workspace, seeds a default project from the current directory, and shows the GPT-powered prompt.

## Extending Zenith

- Replace `ai::local::LocalAiSimulator` with a real GPT-5/GPT-4.x endpoint by implementing the `AiBackend` trait.
- Enrich `project::BuildOrchestrator` with custom pipelines, remote deploy steps, or target autodetection.
- Integrate language servers or runtime diagnostics by publishing `AppEvent::Workspace` updates.

## Roadmap ideas

- Tool-integrated debugging sessions (GDB/LLDB) surfaced in the workspace panel.
- GPU accelerated code analysis and generative previews.
- Collaborative multi-agent review flows leveraging streaming AI responses.
- Deployment blueprints with container, embedded, and bare-metal presets.
