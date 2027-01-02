use crate::output::warn;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SyncFrequency {
    Never,
    AfterEveryModification,
}

#[allow(clippy::derivable_impls)]
impl Default for SyncFrequency {
    fn default() -> Self {
        SyncFrequency::Never
    }
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BulkCommitStrategy {
    Single,
    PerTask,
}

#[allow(clippy::derivable_impls)]
impl Default for BulkCommitStrategy {
    fn default() -> Self {
        BulkCommitStrategy::Single
    }
}

/// What a bare `imorgon` does on an interactive terminal.
#[derive(Debug, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DefaultCommand {
    Tui,
    Next,
}

#[allow(clippy::derivable_impls)]
impl Default for DefaultCommand {
    fn default() -> Self {
        DefaultCommand::Tui
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct Preferences {
    #[serde(default)]
    pub sync_frequency: SyncFrequency,
    #[serde(default)]
    pub bulk_commit_strategy: BulkCommitStrategy,
    #[serde(default)]
    pub default_command: DefaultCommand,
    /// Shell commands to run when starting a task, by setup name.
    #[serde(default)]
    pub setups: HashMap<String, Vec<String>>,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            sync_frequency: SyncFrequency::Never,
            bulk_commit_strategy: BulkCommitStrategy::PerTask,
            default_command: DefaultCommand::Tui,
            setups: HashMap::new(),
        }
    }
}

impl Preferences {
    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|base| base.join("imorgon").join("config.styx"))
    }

    /// Load preferences from config file, or return default if file doesn't exist
    pub fn load() -> Self {
        let config_path = match Self::config_path() {
            Some(path) => path,
            None => return Self::default(),
        };

        let config_content = match fs::read_to_string(config_path) {
            Ok(content) => content,
            Err(_) => return Self::default(),
        };

        serde_styx::from_str(&config_content).unwrap_or_else(|e| {
            warn(&format!("ignoring the config, which can't be read: {}", e));
            Self::default()
        })
    }

    pub fn setup(&self, name: &str) -> Option<&[String]> {
        self.setups
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|(_, commands)| commands.as_slice())
    }

    pub fn setup_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.setups.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }
}
