use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskStorage {
    summary: String,
    tasks: Vec<Task>,
}

impl TaskStorage {
    pub fn summary(&self) -> &str {
        &self.summary
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }
}

impl Default for TaskStorage {
    fn default() -> Self {
        Self {
            summary: Default::default(),
            tasks: Default::default(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    title: String,
    goal: String,
    write_scopes: Vec<PathBuf>,
    read_scopes: Vec<PathBuf>,
}

impl Task {
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn goal(&self) -> &str {
        &self.goal
    }

    pub fn write_scopes(&self) -> &[PathBuf] {
        &self.write_scopes
    }

    pub fn read_scopes(&self) -> &[PathBuf] {
        &self.read_scopes
    }
}
