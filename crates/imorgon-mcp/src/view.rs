use imorgon_core::task::Task;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TaskView {
    /// Stable identifier. Prefer this over `id` when storing a reference for later.
    pub uuid: String,
    /// Short number for humans. Recycled when tasks resolve, so it is not stable over time.
    pub id: i32,
    pub summary: String,
    pub status: String,
    pub priority: String,
    pub project: String,
    pub tags: Vec<String>,
    pub notes: String,
    pub created: String,
    pub due: Option<String>,
    pub resolved: Option<String>,
}

impl From<&Task> for TaskView {
    fn from(task: &Task) -> Self {
        TaskView {
            uuid: task.uuid.clone(),
            id: task.id,
            summary: task.summary.clone(),
            status: task.status.clone(),
            priority: task.priority.clone(),
            project: task.project.clone(),
            tags: task.tags.clone(),
            notes: task.notes.clone(),
            created: task.created.to_rfc3339(),
            due: task.due.map(|d| d.to_rfc3339()),
            resolved: task.resolved.map(|r| r.to_rfc3339()),
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct TaskList {
    pub tasks: Vec<TaskView>,
    pub count: usize,
}

impl TaskList {
    pub fn new(tasks: Vec<TaskView>) -> Self {
        TaskList {
            count: tasks.len(),
            tasks,
        }
    }
}
