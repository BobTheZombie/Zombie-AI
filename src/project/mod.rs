pub mod build;
pub mod language;

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

pub use build::{BuildOrchestrator, BuildRequest, BuildResult, BuildTarget};
pub use language::Language;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub name: String,
    pub root: PathBuf,
    pub languages: Vec<Language>,
    pub last_opened: Option<DateTime<Utc>>,
}

impl ProjectMetadata {
    pub fn display_name(&self) -> String {
        format!("{} ({})", self.name, self.root.display())
    }
}

pub struct ProjectManager {
    projects: RwLock<Vec<ProjectMetadata>>,
    active: RwLock<Option<ProjectMetadata>>,
}

impl ProjectManager {
    pub fn new() -> Self {
        Self {
            projects: RwLock::new(Vec::new()),
            active: RwLock::new(None),
        }
    }

    pub fn projects(&self) -> Vec<ProjectMetadata> {
        self.projects.read().clone()
    }

    pub fn active_project(&self) -> Option<ProjectMetadata> {
        self.active.read().clone()
    }

    pub fn open_project(&self, root: impl Into<PathBuf>) -> anyhow::Result<ProjectMetadata> {
        let root = root.into();
        let name = root
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("project")
            .to_string();
        let mut languages = HashSet::new();

        if root.exists() {
            for entry in
                fs::read_dir(&root).with_context(|| format!("reading {}", root.display()))?
            {
                let entry = entry?;
                if entry.file_type()?.is_file() {
                    if let Some(ext) = entry.path().extension().and_then(|ext| ext.to_str()) {
                        languages.insert(Language::from_extension(ext));
                    }
                }
            }
        }

        let metadata = ProjectMetadata {
            name,
            root: root.clone(),
            languages: languages.into_iter().collect(),
            last_opened: Some(Utc::now()),
        };

        {
            let mut projects = self.projects.write();
            if let Some(existing) = projects
                .iter_mut()
                .find(|project| project.root == metadata.root)
            {
                *existing = metadata.clone();
            } else {
                projects.push(metadata.clone());
            }
        }

        *self.active.write() = Some(metadata.clone());
        Ok(metadata)
    }
}
