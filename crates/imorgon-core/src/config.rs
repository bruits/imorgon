use crate::output::OutputFormat;
use crate::preferences::Preferences;
use std::env;
use std::path::PathBuf;

/// Configuration for the imorgon application
#[derive(Debug, Clone)]
pub struct Config {
    /// Path to the git repository
    pub repo: PathBuf,
    /// Path to the imorgon local state file
    pub state_file: PathBuf,
    /// Path to the IDs file
    pub ids_file: PathBuf,
    /// Context from environment variable
    pub ctx_from_env_var: Option<String>,
    /// User preferences
    pub preferences: Preferences,
    pub format: OutputFormat,
}

/// An empty value counts as unset, which is how callers disable a variable.
pub fn env_var(suffix: &str) -> Option<String> {
    env::var(format!("IMORGON_{}", suffix))
        .ok()
        .filter(|v| !v.is_empty())
}

impl Config {
    /// Creates a new Config from environment variables
    pub fn new() -> Self {
        let ctx_from_env_var = env_var("CONTEXT");

        let home = home::home_dir()
            .or_else(|| env::var("HOME").ok().map(PathBuf::from))
            .expect("Could not determine home directory");

        let repo = match env_var("GIT_REPO") {
            Some(path) => PathBuf::from(path),
            None => home.join(".imorgon"),
        };

        let state_dir = repo.join(".git").join("imorgon");
        let state_file = state_dir.join("state.bin");
        let ids_file = state_dir.join("ids.bin");

        let preferences = Preferences::load();

        Config {
            repo,
            state_file,
            ids_file,
            ctx_from_env_var,
            preferences,
            format: OutputFormat::detect(),
        }
    }

    pub fn is_json(&self) -> bool {
        self.format.is_json()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}
