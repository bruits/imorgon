use imorgon_core::config::Config;
use imorgon_core::constants::*;
use imorgon_core::git::git_commit;
use imorgon_core::local_state::LocalState;
use imorgon_core::lock::RepoLock;
use imorgon_core::query::{TaskRef, parse_query};
use imorgon_core::setup::NO_SETUP;
use imorgon_core::task::Task;
use imorgon_core::taskset::TaskSet;
use rmcp::{
    Json, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{Implementation, ServerCapabilities, ServerInfo},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::view::{ProjectList, ProjectView, SyncResult, TagList, TaskList, TaskView};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListTasksRequest {
    /// Only tasks with this status: pending, active, paused, resolved, template.
    pub status: Option<String>,
    /// Only tasks in this project.
    pub project: Option<String>,
    /// Only tasks carrying every one of these tags.
    pub tags: Option<Vec<String>>,
    /// Only tasks with this priority: P0 (critical) to P3 (low).
    pub priority: Option<String>,
    /// Case-insensitive substring match against summary and notes.
    pub search: Option<String>,
    /// Apply the user's saved context filter. Defaults to false so agents see everything.
    pub use_context: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct TaskRefRequest {
    /// A task UUID, a UUID prefix of at least 8 characters, or a short numeric id.
    pub task: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddTaskRequest {
    /// One-line description of the task.
    pub summary: String,
    pub project: Option<String>,
    pub tags: Option<Vec<String>>,
    /// P0 (critical) to P3 (low). Defaults to P2.
    pub priority: Option<String>,
    /// Due date as YYYY-MM-DD, or a phrase like "tomorrow" or "next friday".
    pub due: Option<String>,
    /// Markdown notes attached to the task.
    pub notes: Option<String>,
    /// Which of the user's configured setups to run when they start this task. Leave it out to use
    /// the one named after the project; "none" runs nothing.
    pub setup: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ModifyTaskRequest {
    /// A task UUID, a UUID prefix of at least 8 characters, or a short numeric id.
    pub task: String,
    pub summary: Option<String>,
    pub project: Option<String>,
    /// Replaces the existing tag list entirely.
    pub tags: Option<Vec<String>>,
    pub priority: Option<String>,
    /// Due date as YYYY-MM-DD, or a phrase like "tomorrow". Pass "none" to clear it.
    pub due: Option<String>,
    /// Which of the user's configured setups to run when they start this task. Leave it out to use
    /// the one named after the project; "none" runs nothing.
    pub setup: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddNoteRequest {
    /// A task UUID, a UUID prefix of at least 8 characters, or a short numeric id.
    pub task: String,
    /// Markdown appended to the task's existing notes.
    pub note: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ClaimTaskRequest {
    /// A task UUID, a UUID prefix of at least 8 characters, or a short numeric id.
    pub task: String,
    /// Who is claiming, in words the user will recognise, such as "Claude in website".
    pub claimed_by: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReleaseTaskRequest {
    /// A task UUID, a UUID prefix of at least 8 characters, or a short numeric id.
    pub task: String,
    /// Markdown appended to the task's notes: what was done and what is left.
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TaskServer {
    conf: Config,
    tool_router: ToolRouter<Self>,
}

impl TaskServer {
    pub fn new(conf: Config) -> Self {
        TaskServer {
            conf,
            tool_router: Self::tool_router(),
        }
    }

    fn load(&self, include_resolved: bool) -> Result<TaskSet, String> {
        TaskSet::load(&self.conf.repo, &self.conf.ids_file, include_resolved)
            .map_err(|e| e.to_string())
    }

    fn validate_setup(&self, raw: &str) -> Result<String, String> {
        let known = self.conf.preferences.setup(raw).is_some();
        if known || raw.is_empty() || raw.eq_ignore_ascii_case(NO_SETUP) {
            return Ok(raw.to_lowercase());
        }

        let names = self.conf.preferences.setup_names();
        Err(if names.is_empty() {
            format!("no setup named '{}': the user has not configured any", raw)
        } else {
            format!("no setup named '{}': use {}", raw, names.join(", "))
        })
    }

    fn lock(&self) -> Result<RepoLock, String> {
        RepoLock::acquire(&self.conf.repo).map_err(|e| e.to_string())
    }

    /// Marks the commit as agent-made so `git log` in the task repo stays auditable.
    fn commit(&self, message: &str) -> Result<(), String> {
        git_commit(&self.conf.repo, &format!("{} [via mcp]", message))
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn find(ts: &TaskSet, reference: &str) -> Result<Task, String> {
        let task_ref = TaskRef::parse(reference).ok_or_else(|| {
            format!(
                "'{}' is not a task reference: expected a UUID, an 8+ character UUID prefix, or a number",
                reference
            )
        })?;

        ts.resolve_ref(&task_ref)
            .cloned()
            .map_err(|e| e.to_string())
    }
}

fn parse_due(raw: &str) -> Result<Option<chrono::DateTime<chrono::Utc>>, String> {
    if raw.eq_ignore_ascii_case("none") || raw.is_empty() {
        return Ok(None);
    }

    let query = parse_query(&[format!("due:{}", raw)]).map_err(|e| e.to_string())?;
    query
        .due
        .map(Some)
        .ok_or_else(|| format!("could not read '{}' as a due date", raw))
}

fn validate_priority(raw: &str) -> Result<String, String> {
    let upper = raw.to_uppercase();
    if is_valid_priority(&upper) {
        Ok(upper)
    } else {
        Err(format!("'{}' is not a priority: use P0, P1, P2 or P3", raw))
    }
}

#[tool_router(router = tool_router)]
impl TaskServer {
    #[tool(
        name = "list_tasks",
        description = "List tasks, optionally filtered by status, project, tags, priority or a text search. Returns non-resolved tasks unless status is 'resolved'."
    )]
    pub async fn list_tasks(
        &self,
        params: Parameters<ListTasksRequest>,
    ) -> Result<Json<TaskList>, String> {
        let req = params.0;
        let wants_resolved = req.status.as_deref() == Some(STATUS_RESOLVED);
        let mut ts = self.load(wants_resolved)?;

        if wants_resolved {
            ts.unhide();
        }

        if req.use_context.unwrap_or(false) {
            let state = LocalState::load(&self.conf.state_file);
            ts.filter(state.get_context());
        }

        if let Some(status) = req.status.as_deref() {
            if !is_valid_status(status) {
                return Err(format!("'{}' is not a known status", status));
            }
            ts.filter_by_status(status);
        }

        let priority = match req.priority.as_deref() {
            Some(p) => Some(validate_priority(p)?),
            None => None,
        };
        let search = req.search.map(|s| s.to_lowercase());

        let tasks: Vec<TaskView> = ts
            .tasks()
            .into_iter()
            .filter(|t| {
                req.project
                    .as_deref()
                    .is_none_or(|p| t.project.eq_ignore_ascii_case(p))
            })
            .filter(|t| {
                req.tags
                    .as_ref()
                    .is_none_or(|tags| tags.iter().all(|tag| t.tags.contains(tag)))
            })
            .filter(|t| priority.as_deref().is_none_or(|p| t.priority == p))
            .filter(|t| {
                search.as_deref().is_none_or(|s| {
                    t.summary.to_lowercase().contains(s) || t.notes.to_lowercase().contains(s)
                })
            })
            .map(TaskView::from)
            .collect();

        Ok(Json(TaskList::new(tasks)))
    }

    #[tool(
        name = "get_task",
        description = "Fetch one task in full, including its markdown notes."
    )]
    pub async fn get_task(
        &self,
        params: Parameters<TaskRefRequest>,
    ) -> Result<Json<TaskView>, String> {
        let ts = self.load(true)?;
        let task = Self::find(&ts, &params.0.task)?;
        Ok(Json(TaskView::from(&task)))
    }

    #[tool(
        name = "add_task",
        description = "Create a new task. Returns the created task, including the UUID to use for later references."
    )]
    pub async fn add_task(
        &self,
        params: Parameters<AddTaskRequest>,
    ) -> Result<Json<TaskView>, String> {
        let req = params.0;

        if req.summary.trim().is_empty() {
            return Err("summary cannot be empty".to_string());
        }

        let priority = match req.priority.as_deref() {
            Some(p) => validate_priority(p)?,
            None => PRIORITY_NORMAL.to_string(),
        };

        let due = match req.due.as_deref() {
            Some(raw) => parse_due(raw)?,
            None => None,
        };

        let setup = match req.setup.as_deref() {
            Some(raw) => self.validate_setup(raw)?,
            None => String::new(),
        };

        let _lock = self.lock()?;
        let mut ts = self.load(false)?;
        let task = Task {
            write_pending: true,
            status: STATUS_PENDING.to_string(),
            summary: req.summary.clone(),
            project: req.project.unwrap_or_default(),
            tags: req.tags.unwrap_or_default(),
            priority,
            due,
            notes: req.notes.unwrap_or_default(),
            setup,
            ..Default::default()
        };

        let task = ts.load_and_return(task).map_err(|e| e.to_string())?;
        ts.save_pending_changes().map_err(|e| e.to_string())?;
        self.commit(&format!("Added {}: {}", task.id, task.summary))?;

        Ok(Json(TaskView::from(&task)))
    }

    #[tool(
        name = "modify_task",
        description = "Change a task's summary, project, tags, priority, due date or setup. Only the fields you pass are changed."
    )]
    pub async fn modify_task(
        &self,
        params: Parameters<ModifyTaskRequest>,
    ) -> Result<Json<TaskView>, String> {
        let req = params.0;
        let _lock = self.lock()?;
        let mut ts = self.load(true)?;
        let mut task = Self::find(&ts, &req.task)?;

        if let Some(summary) = req.summary {
            task.summary = summary;
        }
        if let Some(project) = req.project {
            task.project = project;
        }
        if let Some(tags) = req.tags {
            task.tags = tags;
        }
        if let Some(priority) = req.priority.as_deref() {
            task.priority = validate_priority(priority)?;
        }
        if let Some(due) = req.due.as_deref() {
            task.due = parse_due(due)?;
        }
        if let Some(setup) = req.setup.as_deref() {
            task.setup = self.validate_setup(setup)?;
        }

        task.write_pending = true;
        let uuid = task.uuid.clone();
        let summary = task.summary.clone();
        ts.update_task(task).map_err(|e| e.to_string())?;
        ts.save_pending_changes().map_err(|e| e.to_string())?;
        self.commit(&format!("Modified {}", summary))?;

        let updated = ts
            .get_by_uuid(&uuid)
            .ok_or_else(|| "task vanished after update".to_string())?;
        Ok(Json(TaskView::from(updated)))
    }

    #[tool(name = "resolve_task", description = "Mark a task as done.")]
    pub async fn resolve_task(
        &self,
        params: Parameters<TaskRefRequest>,
    ) -> Result<Json<TaskView>, String> {
        self.set_status(&params.0.task, STATUS_RESOLVED, "Resolved")
            .await
    }

    #[tool(
        name = "start_task",
        description = "Mark a task as active, meaning the user is working on it now. To take a task yourself, use claim_task."
    )]
    pub async fn start_task(
        &self,
        params: Parameters<TaskRefRequest>,
    ) -> Result<Json<TaskView>, String> {
        self.set_status(&params.0.task, STATUS_ACTIVE, "Started")
            .await
    }

    #[tool(name = "stop_task", description = "Pause an active task.")]
    pub async fn stop_task(
        &self,
        params: Parameters<TaskRefRequest>,
    ) -> Result<Json<TaskView>, String> {
        self.set_status(&params.0.task, STATUS_PAUSED, "Stopped")
            .await
    }

    #[tool(
        name = "claim_task",
        description = "Claim a task before working on it, so other agents leave it alone. Only one claim succeeds; if this fails because the task is already claimed, pick another task. The claim ends when the task is resolved or released."
    )]
    pub async fn claim_task(
        &self,
        params: Parameters<ClaimTaskRequest>,
    ) -> Result<Json<TaskView>, String> {
        let req = params.0;
        self.change_claim(&req.task, "Claimed", |ts, uuid| {
            ts.claim(uuid, &req.claimed_by)
        })
    }

    #[tool(
        name = "release_task",
        description = "Give up your claim on a task you are no longer working on. Do not release another agent's claim unless the user asks."
    )]
    pub async fn release_task(
        &self,
        params: Parameters<ReleaseTaskRequest>,
    ) -> Result<Json<TaskView>, String> {
        let req = params.0;
        let note = req.note.unwrap_or_default();
        self.change_claim(&req.task, "Released", |ts, uuid| ts.release(uuid, &note))
    }

    #[tool(
        name = "add_note",
        description = "Append markdown to a task's notes, leaving existing notes intact."
    )]
    pub async fn add_note(
        &self,
        params: Parameters<AddNoteRequest>,
    ) -> Result<Json<TaskView>, String> {
        let req = params.0;
        let _lock = self.lock()?;
        let mut ts = self.load(true)?;
        let mut task = Self::find(&ts, &req.task)?;

        if !task.notes.is_empty() {
            task.notes.push('\n');
        }
        task.notes.push_str(&req.note);
        task.write_pending = true;

        let uuid = task.uuid.clone();
        let summary = task.summary.clone();
        ts.update_task(task).map_err(|e| e.to_string())?;
        ts.save_pending_changes().map_err(|e| e.to_string())?;
        self.commit(&format!("Noted on {}", summary))?;

        let updated = ts
            .get_by_uuid(&uuid)
            .ok_or_else(|| "task vanished after update".to_string())?;
        Ok(Json(TaskView::from(updated)))
    }

    #[tool(
        name = "list_projects",
        description = "List every project with its task counts, useful for grouping work."
    )]
    pub async fn list_projects(&self) -> Result<Json<ProjectList>, String> {
        let ts = self.load(true)?;
        let projects: Vec<ProjectView> = ts.get_projects().iter().map(ProjectView::from).collect();

        Ok(Json(ProjectList::new(projects)))
    }

    #[tool(name = "list_tags", description = "List every tag currently in use.")]
    pub async fn list_tags(&self) -> Result<Json<TagList>, String> {
        let ts = self.load(true)?;
        Ok(Json(TagList::new(ts.get_tags())))
    }

    #[tool(
        name = "sync",
        description = "Pull and push the task repository against its git remote."
    )]
    pub async fn sync(&self) -> Result<Json<SyncResult>, String> {
        let _lock = self.lock()?;
        let summary = imorgon_core::commands::cmd_sync(&self.conf.repo.to_string_lossy(), true)
            .map_err(|e| e.to_string())?;
        Ok(Json(SyncResult { summary }))
    }
}

impl TaskServer {
    fn change_claim(
        &self,
        reference: &str,
        verb: &str,
        change: impl FnOnce(&mut TaskSet, &str) -> imorgon_core::Result<()>,
    ) -> Result<Json<TaskView>, String> {
        let _lock = self.lock()?;
        let mut ts = self.load(true)?;
        let task = Self::find(&ts, reference)?;

        change(&mut ts, &task.uuid).map_err(|e| e.to_string())?;
        ts.save_pending_changes().map_err(|e| e.to_string())?;
        self.commit(&format!("{} {}", verb, task.summary))?;

        let updated = Self::find(&ts, &task.uuid)?;
        Ok(Json(TaskView::from(&updated)))
    }

    async fn set_status(
        &self,
        reference: &str,
        status: &str,
        verb: &str,
    ) -> Result<Json<TaskView>, String> {
        let _lock = self.lock()?;
        let mut ts = self.load(true)?;
        let mut task = Self::find(&ts, reference)?;

        if task.status == status {
            return Err(format!("task {} is already {}", task.id, status));
        }

        task.status = status.to_string();
        task.write_pending = true;
        if status == STATUS_RESOLVED {
            task.resolved = Some(chrono::Utc::now());
        }

        let uuid = task.uuid.clone();
        let summary = task.summary.clone();
        ts.update_task(task).map_err(|e| e.to_string())?;
        ts.save_pending_changes().map_err(|e| e.to_string())?;
        self.commit(&format!("{} {}", verb, summary))?;

        let updated = ts
            .get_by_uuid(&uuid)
            .ok_or_else(|| "task vanished after update".to_string())?;
        Ok(Json(TaskView::from(updated)))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for TaskServer {
    fn get_info(&self) -> ServerInfo {
        let mut info = ServerInfo::new(ServerCapabilities::builder().enable_tools().build());
        info.server_info = Implementation::new("imorgon", env!("CARGO_PKG_VERSION"))
            .with_title("imorgon")
            .with_description("Git-backed personal task tracker");

        info.with_instructions(
            "Read and write the user's imorgon task list, a git-backed personal task tracker.\n\
             Reference tasks by `uuid` when acting on something you looked up earlier: the short \
             numeric `id` is reused after tasks resolve and differs between machines.\n\
             Other agents may be working from the same list: `claim_task` before you start on a task, \
             skip tasks whose `claimed_by` is someone else, and `release_task` with a note if you \
             stop before it is done.\n\
             Every write is committed to git, so the user can review with `imorgon git log` and \
             revert with `imorgon undo`.",
        )
    }
}
