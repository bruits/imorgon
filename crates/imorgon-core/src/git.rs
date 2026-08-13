use crate::Result;
use git2::Repository;
use std::path::Path;

use crate::util::{confirm_or_abort, is_interactive};

pub fn ensure_repo_exists(repo_path: &Path) -> Result<bool> {
    // Check for git required
    if std::process::Command::new("git")
        .arg("--version")
        .output()
        .is_err()
    {
        return Err(crate::ImorgonError::Other(
            "git required, please install".to_string(),
        ));
    }

    let git_dir = repo_path.join(".git");

    if !git_dir.exists() {
        if is_interactive() {
            confirm_or_abort(&format!(
                "Could not find imorgon repository at {} -- create?",
                repo_path.display()
            ))?;
        }

        std::fs::create_dir_all(repo_path)?;
        Repository::init(repo_path)?;

        // Return true to indicate repo was just created
        return Ok(true);
    }
    Ok(false)
}

/// Call before writing: a failed commit strands the task on disk and invites a duplicate retry.
pub fn ensure_committer_identity(repo_path: &Path) -> Result<()> {
    use std::process::Command;

    let output = Command::new("git")
        .args([
            "-C",
            &repo_path.to_string_lossy(),
            "var",
            "GIT_COMMITTER_IDENT",
        ])
        .output()?;

    if output.status.success() {
        return Ok(());
    }

    Err(crate::ImorgonError::GitCommand(
        "git has no identity configured, so imorgon cannot record changes. Set one with:\n\
         \tgit config --global user.name \"Your Name\"\n\
         \tgit config --global user.email \"you@example.com\""
            .to_string(),
    ))
}

/// Never writes to stdout: callers own that stream and may be emitting JSON on it.
pub fn git_commit(repo_path: &Path, message: &str) -> Result<String> {
    use std::process::Command;

    // diff-index needs a HEAD, so a repo with no commits yet has to skip the change check.
    let objects_dir = repo_path.join(".git/objects");
    let brand_new = if let Ok(entries) = std::fs::read_dir(&objects_dir) {
        entries.count() <= 2
    } else {
        return Err(crate::ImorgonError::GitCommand(
            "failed to read git objects directory".to_string(),
        ));
    };

    let add_output = Command::new("git")
        .args(["-C", &repo_path.to_string_lossy(), "add", "."])
        .output()?;
    if !add_output.status.success() {
        return Err(crate::ImorgonError::GitCommand(format!(
            "git add failed: {}",
            String::from_utf8_lossy(&add_output.stderr).trim()
        )));
    }

    if !brand_new {
        let diff = Command::new("git")
            .args([
                "-C",
                &repo_path.to_string_lossy(),
                "diff-index",
                "--quiet",
                "HEAD",
                "--",
            ])
            .output()?;
        if diff.status.success() {
            return Ok("no changes".to_string());
        }
    }

    let commit_output = Command::new("git")
        .args([
            "-C",
            &repo_path.to_string_lossy(),
            "commit",
            "--no-gpg-sign",
            "-m",
            message,
        ])
        .output()?;

    if !commit_output.status.success() {
        return Err(crate::ImorgonError::GitCommand(format!(
            "git commit failed: {}",
            String::from_utf8_lossy(&commit_output.stderr).trim()
        )));
    }

    let stdout = String::from_utf8_lossy(&commit_output.stdout);
    Ok(stdout
        .lines()
        .find(|line| line.contains("changed"))
        .map(|line| line.trim().to_string())
        .unwrap_or_else(|| "committed".to_string()))
}

fn get_current_branch(repo_path: &str) -> Result<String> {
    use std::process::Command;

    let output = Command::new("git")
        .args(["-C", repo_path, "branch", "--show-current"])
        .output()?;

    if !output.status.success() {
        return Err(crate::ImorgonError::Other(
            "failed to get current branch".to_string(),
        ));
    }

    let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();

    if branch.is_empty() {
        return Err(crate::ImorgonError::Other("not on a branch".to_string()));
    }

    Ok(branch)
}

fn has_upstream_branch(repo_path: &str, branch: &str) -> Result<bool> {
    use std::process::Command;

    let output = Command::new("git")
        .args([
            "-C",
            repo_path,
            "rev-parse",
            "--abbrev-ref",
            &format!("{}@{{upstream}}", branch),
        ])
        .output()?;

    Ok(output.status.success())
}

fn has_remote(repo_path: &str) -> Result<bool> {
    use std::process::Command;

    let output = Command::new("git")
        .args(["-C", repo_path, "remote"])
        .output()?;

    if !output.status.success() {
        return Ok(false);
    }

    let remotes = String::from_utf8_lossy(&output.stdout);
    Ok(!remotes.trim().is_empty())
}

pub fn git_pull(repo_path: &str, quiet: bool) -> Result<String> {
    use std::process::Command;

    if !has_remote(repo_path)? {
        return Err(crate::ImorgonError::GitCommand(
            "No remote configured. Add a remote with: imorgon git remote add origin <url>"
                .to_string(),
        ));
    }

    let branch = get_current_branch(repo_path)?;
    let has_upstream = has_upstream_branch(repo_path, &branch)?;

    let mut cmd = if has_upstream {
        let mut c = Command::new("git");
        c.args([
            "-C",
            repo_path,
            "pull",
            "--ff",
            "--no-rebase",
            "--no-edit",
            "--commit",
            "--allow-unrelated-histories",
        ]);
        c
    } else {
        let mut c = Command::new("git");
        c.args([
            "-C",
            repo_path,
            "pull",
            "--set-upstream",
            "origin",
            &branch,
            "--ff",
            "--no-rebase",
            "--no-edit",
            "--commit",
            "--allow-unrelated-histories",
        ]);
        c
    };

    let output = run_capturing_stdout(&mut cmd, quiet)?;
    if !output.status.success() {
        return Err(crate::ImorgonError::GitCommand(format!(
            "git pull failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.trim() == "Already up to date." || stdout.trim() == "Already up-to-date." {
        return Ok("up to date".to_string());
    }

    let file_count = stdout.lines().filter(|l| l.contains('|')).count();
    if file_count > 0 {
        Ok(format!("pulled {} file(s)", file_count))
    } else {
        Ok("pulled".to_string())
    }
}

pub fn git_push(repo_path: &str, quiet: bool) -> Result<String> {
    use std::process::Command;

    if !has_remote(repo_path)? {
        return Err(crate::ImorgonError::GitCommand(
            "No remote configured. Add a remote with: imorgon git remote add origin <url>"
                .to_string(),
        ));
    }

    let branch = get_current_branch(repo_path)?;
    let has_upstream = has_upstream_branch(repo_path, &branch)?;

    let mut cmd = if has_upstream {
        let mut c = Command::new("git");
        c.args(["-C", repo_path, "push"]);
        c
    } else {
        let mut c = Command::new("git");
        c.args(["-C", repo_path, "push", "-u", "origin", &branch]);
        c
    };

    // git push reports to stderr, so it must be captured to be inspected, then replayed.
    let output = cmd.stdout(std::process::Stdio::piped()).output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        return Err(crate::ImorgonError::GitCommand(format!(
            "git push failed: {}",
            stderr.trim()
        )));
    }

    if !quiet && !stderr.trim().is_empty() {
        eprint!("{}", stderr);
    }

    if stderr.contains("Everything up-to-date") {
        Ok("already pushed".to_string())
    } else {
        Ok("pushed".to_string())
    }
}

/// Always captures stdout so JSON output stays clean; git's progress lives on stderr.
fn run_capturing_stdout(
    cmd: &mut std::process::Command,
    quiet: bool,
) -> Result<std::process::Output> {
    use std::process::Stdio;

    cmd.stdout(Stdio::piped());
    if quiet {
        cmd.stderr(Stdio::piped());
        Ok(cmd.output()?)
    } else {
        let child = cmd.stderr(Stdio::inherit()).spawn()?;
        Ok(child.wait_with_output()?)
    }
}

pub fn git_reset(repo_path: &Path) -> Result<()> {
    let repo = Repository::open(repo_path)?;

    // Reset to HEAD~1 (one commit back)
    let head = repo.head()?;
    let head_commit = head.peel_to_commit()?;

    let parent = head_commit.parent(0).map_err(|_| {
        crate::ImorgonError::Git(git2::Error::from_str("no parent commit to reset to"))
    })?;

    repo.reset(parent.as_object(), git2::ResetType::Hard, None)?;
    Ok(())
}
