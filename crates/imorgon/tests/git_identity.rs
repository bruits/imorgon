mod common;

use common::TestRepo;
use std::process::Command;

/// A repo whose only identity would come from git's global config, which this test hides.
fn run_without_identity(repo: &TestRepo, args: &[&str]) -> std::process::Output {
    Command::new(
        std::env::current_exe()
            .expect("no test exe")
            .parent()
            .and_then(|p| p.parent())
            .expect("no target dir")
            .join("imorgon"),
    )
    .args(args)
    .env("IMORGON_GIT_REPO", repo.path())
    .env("XDG_CONFIG_HOME", "/nonexistent")
    .env("IMORGON_CONTEXT", "")
    .env("GIT_CONFIG_GLOBAL", "/dev/null")
    .env("GIT_CONFIG_SYSTEM", "/dev/null")
    .env_remove("GIT_AUTHOR_NAME")
    .env_remove("GIT_AUTHOR_EMAIL")
    .env_remove("GIT_COMMITTER_NAME")
    .env_remove("GIT_COMMITTER_EMAIL")
    .output()
    .expect("failed to run imorgon")
}

fn strip_identity(repo: &TestRepo) {
    for key in ["user.name", "user.email"] {
        Command::new("git")
            .args(["config", "--unset", key])
            .current_dir(repo.path())
            .status()
            .expect("failed to unset git identity");
    }
}

#[test]
fn a_write_without_a_git_identity_fails_before_creating_the_task() {
    let repo = TestRepo::new();
    strip_identity(&repo);

    let output = run_without_identity(&repo, &["add", "Should not be created"]);

    assert!(
        !output.status.success(),
        "add should fail without a git identity"
    );

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("git config --global user.email"),
        "error should say how to fix it, got: {stderr}"
    );

    let pending = repo.path().join("pending");
    let created = pending
        .read_dir()
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(
        created, 0,
        "the task must not be written when it cannot be committed"
    );
}

#[test]
fn reads_still_work_without_a_git_identity() {
    let repo = TestRepo::new();
    let setup = Command::new(
        std::env::current_exe()
            .expect("no test exe")
            .parent()
            .and_then(|p| p.parent())
            .expect("no target dir")
            .join("imorgon"),
    )
    .args(["add", "Existing task"])
    .env("IMORGON_GIT_REPO", repo.path())
    .env("XDG_CONFIG_HOME", "/nonexistent")
    .env("IMORGON_CONTEXT", "")
    .output()
    .expect("failed to seed task");
    assert!(setup.status.success(), "setup add failed");

    strip_identity(&repo);
    let output = run_without_identity(&repo, &["next"]);

    assert!(
        output.status.success(),
        "reads should not require an identity: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Existing task"));
}
