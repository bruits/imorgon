use crate::config::Config;
use crate::error::{ImorgonError, Result};
use crate::task::Task;
use std::process::{Command, Stdio};

/// Names no setup, for a task that should not open what its project normally does.
pub const NO_SETUP: &str = "none";

/// Runs the commands that get a task ready to work on, without waiting for them.
///
/// A task only ever names a setup. The commands come from this machine's config, so a task that
/// was synced in or written by an agent cannot bring its own.
pub fn launch(conf: &Config, task: &Task) -> Result<()> {
    let commands = match conf.preferences.setup(&task.setup) {
        Some(commands) => commands,
        None if task.setup.is_empty() => match conf.preferences.setup(&task.project) {
            Some(commands) => commands,
            None => return Ok(()),
        },
        None if task.setup == NO_SETUP => return Ok(()),
        None => {
            return Err(ImorgonError::Conflict(format!(
                "no setup named '{}' in the config",
                task.setup
            )));
        }
    };

    for command in commands {
        spawn(command, task)?;
    }

    Ok(())
}

fn spawn(command: &str, task: &Task) -> Result<()> {
    let mut shell = if cfg!(windows) {
        let mut shell = Command::new("cmd");
        shell.arg("/C");
        shell
    } else {
        let mut shell = Command::new("sh");
        shell.arg("-c");
        shell
    };

    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut shell, 0);

    shell
        .arg(command)
        .env("IMORGON_TASK_UUID", &task.uuid)
        .env("IMORGON_TASK_SUMMARY", &task.summary)
        .env("IMORGON_TASK_PROJECT", &task.project)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    Ok(())
}
