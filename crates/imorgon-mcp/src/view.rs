use imorgon_core::task::Task;
use imorgon_core::taskset::Project;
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
    /// Who is working on this task. Leave it alone unless that is you.
    pub claimed_by: Option<String>,
    /// The setup that opens what the user needs when they start this task, when it is not simply the project's own.
    pub setup: Option<String>,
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
            setup: Some(task.setup.clone()).filter(|s| !s.is_empty()),
            claimed_by: Some(task.delegated_to.clone()).filter(|c| !c.is_empty()),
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

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ProjectView {
    pub name: String,
    /// Total tasks in the project, resolved ones included.
    pub tasks: usize,
    pub tasks_resolved: usize,
    /// True when a task in this project is currently active.
    pub active: bool,
    /// Highest priority among the project's unresolved tasks.
    pub priority: String,
}

impl From<&Project> for ProjectView {
    fn from(project: &Project) -> Self {
        ProjectView {
            name: project.name.clone(),
            tasks: project.tasks,
            tasks_resolved: project.tasks_resolved,
            active: project.active,
            priority: project.priority.clone(),
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ProjectList {
    pub projects: Vec<ProjectView>,
    pub count: usize,
}

impl ProjectList {
    pub fn new(projects: Vec<ProjectView>) -> Self {
        ProjectList {
            count: projects.len(),
            projects,
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct TagList {
    pub tags: Vec<String>,
    pub count: usize,
}

impl TagList {
    pub fn new(tags: Vec<String>) -> Self {
        TagList {
            count: tags.len(),
            tags,
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SyncResult {
    /// Human-readable outcome, such as "up to date, pushed".
    pub summary: String,
}
