use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::project::Language;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkspaceBuffer {
    pub id: Uuid,
    pub path: PathBuf,
    pub language: Language,
    pub content: String,
    pub is_dirty: bool,
    pub last_modified: DateTime<Utc>,
}

impl WorkspaceBuffer {
    pub fn title(&self) -> String {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("untitled")
            .to_string()
    }
}

#[derive(Clone, Debug)]
pub enum WorkspaceEvent {
    BufferOpened(WorkspaceBuffer),
    BufferUpdated(WorkspaceBuffer),
    BufferSaved(WorkspaceBuffer),
}

pub struct WorkspaceService {
    buffers: RwLock<Vec<WorkspaceBuffer>>,
    active_buffer: RwLock<Option<Uuid>>,
}

impl WorkspaceService {
    pub fn new() -> Self {
        Self {
            buffers: RwLock::new(Vec::new()),
            active_buffer: RwLock::new(None),
        }
    }

    pub fn buffers(&self) -> Vec<WorkspaceBuffer> {
        self.buffers.read().clone()
    }

    pub fn active_buffer(&self) -> Option<WorkspaceBuffer> {
        let active = *self.active_buffer.read();
        active.and_then(|id| {
            self.buffers
                .read()
                .iter()
                .cloned()
                .find(|buffer| buffer.id == id)
        })
    }

    pub fn set_active_buffer(&self, id: Uuid) {
        *self.active_buffer.write() = Some(id);
    }

    pub fn open(&self, path: impl Into<PathBuf>) -> anyhow::Result<WorkspaceBuffer> {
        let path = path.into();
        let content =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        self.open_with_content(path, content)
    }

    pub fn open_with_content(
        &self,
        path: PathBuf,
        content: String,
    ) -> anyhow::Result<WorkspaceBuffer> {
        let language = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(Language::from_extension)
            .unwrap_or(Language::Other("txt".to_string()));
        let buffer = WorkspaceBuffer {
            id: Uuid::new_v4(),
            path,
            language,
            content,
            is_dirty: false,
            last_modified: Utc::now(),
        };
        self.buffers.write().push(buffer.clone());
        *self.active_buffer.write() = Some(buffer.id);
        Ok(buffer)
    }

    pub fn update_content(&self, id: Uuid, content: String) -> Option<WorkspaceBuffer> {
        let mut buffers = self.buffers.write();
        let buffer = buffers.iter_mut().find(|buffer| buffer.id == id)?;
        buffer.content = content;
        buffer.is_dirty = true;
        buffer.last_modified = Utc::now();
        Some(buffer.clone())
    }

    pub fn save(&self, id: Uuid) -> anyhow::Result<WorkspaceBuffer> {
        let buffer = {
            let mut buffers = self.buffers.write();
            let buffer = buffers
                .iter_mut()
                .find(|buffer| buffer.id == id)
                .context("buffer not found")?;
            fs::write(&buffer.path, &buffer.content)
                .with_context(|| format!("writing {}", buffer.path.display()))?;
            buffer.is_dirty = false;
            buffer.last_modified = Utc::now();
            buffer.clone()
        };
        Ok(buffer)
    }

    pub fn create_virtual_file(
        &self,
        name: impl Into<String>,
        language: Language,
    ) -> WorkspaceBuffer {
        let name = name.into();
        let buffer = WorkspaceBuffer {
            id: Uuid::new_v4(),
            path: PathBuf::from(&name),
            language,
            content: String::new(),
            is_dirty: false,
            last_modified: Utc::now(),
        };
        self.buffers.write().push(buffer.clone());
        *self.active_buffer.write() = Some(buffer.id);
        buffer
    }
}
