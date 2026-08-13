use thiserror::Error;

// Public contract: scripts branch on these, so never renumber.
pub const EXIT_OK: i32 = 0;
pub const EXIT_USAGE: i32 = 1;
pub const EXIT_NOT_FOUND: i32 = 2;
pub const EXIT_CONFLICT: i32 = 3;
pub const EXIT_GIT: i32 = 4;
pub const EXIT_IO: i32 = 5;
pub const EXIT_ABORTED: i32 = 6;
pub const EXIT_INTERNAL: i32 = 70;

#[derive(Error, Debug)]
pub enum ImorgonError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML serialization error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("Git error: {0}")]
    Git(#[from] git2::Error),

    #[error("UUID error: {0}")]
    Uuid(#[from] uuid::Error),

    #[error("Bincode error: {0}")]
    Bincode(#[from] bincode::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Invalid UUID: {0}")]
    InvalidUuid(String),

    #[error("Invalid status: {0}")]
    InvalidStatus(String),

    #[error("Invalid priority: {0}")]
    InvalidPriority(String),

    #[error("Invalid status transition from {0} to {1}")]
    InvalidStatusTransition(String, String),

    #[error("Task not found: {0}")]
    TaskNotFound(String),

    #[error("Ambiguous task reference '{0}' matches {1} tasks")]
    AmbiguousRef(String, usize),

    #[error("Repository not found: {0}")]
    RepoNotFound(String),

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("{0}")]
    Conflict(String),

    #[error("Git operation failed: {0}")]
    GitCommand(String),

    #[error("Aborted")]
    Aborted,

    #[error("{0}")]
    Other(String),
}

impl ImorgonError {
    // Public contract: emitted as error.code in JSON mode, so never rename.
    pub fn code(&self) -> &'static str {
        match self {
            ImorgonError::Io(_) => "io_error",
            ImorgonError::Yaml(_) => "serialization_error",
            ImorgonError::Git(_) | ImorgonError::GitCommand(_) => "git_error",
            ImorgonError::Uuid(_) | ImorgonError::InvalidUuid(_) => "invalid_uuid",
            ImorgonError::Bincode(_) => "state_error",
            ImorgonError::Json(_) => "serialization_error",
            ImorgonError::InvalidStatus(_) => "invalid_status",
            ImorgonError::InvalidPriority(_) => "invalid_priority",
            ImorgonError::InvalidStatusTransition(_, _) => "invalid_status_transition",
            ImorgonError::TaskNotFound(_) => "task_not_found",
            ImorgonError::AmbiguousRef(_, _) => "ambiguous_ref",
            ImorgonError::RepoNotFound(_) => "repo_not_found",
            ImorgonError::Parse(_) => "usage_error",
            ImorgonError::Conflict(_) => "conflict",
            ImorgonError::Aborted => "aborted",
            ImorgonError::Other(_) => "error",
        }
    }

    /// True when the reader went away, as in `imorgon | head`, which is not a failure.
    pub fn is_broken_pipe(&self) -> bool {
        match self {
            ImorgonError::Io(e) => e.kind() == std::io::ErrorKind::BrokenPipe,
            ImorgonError::Json(e) => e.io_error_kind() == Some(std::io::ErrorKind::BrokenPipe),
            _ => false,
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            ImorgonError::Parse(_)
            | ImorgonError::InvalidStatus(_)
            | ImorgonError::InvalidPriority(_)
            | ImorgonError::InvalidUuid(_)
            | ImorgonError::Uuid(_) => EXIT_USAGE,
            ImorgonError::TaskNotFound(_) | ImorgonError::RepoNotFound(_) => EXIT_NOT_FOUND,
            ImorgonError::AmbiguousRef(_, _)
            | ImorgonError::InvalidStatusTransition(_, _)
            | ImorgonError::Conflict(_) => EXIT_CONFLICT,
            ImorgonError::Git(_) | ImorgonError::GitCommand(_) => EXIT_GIT,
            ImorgonError::Io(_) => EXIT_IO,
            ImorgonError::Aborted => EXIT_ABORTED,
            ImorgonError::Yaml(_)
            | ImorgonError::Json(_)
            | ImorgonError::Bincode(_)
            | ImorgonError::Other(_) => EXIT_INTERNAL,
        }
    }
}

pub type Result<T> = std::result::Result<T, ImorgonError>;
