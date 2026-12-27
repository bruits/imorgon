mod common;

#[test]
fn git_arguments_reach_git_unchanged() {
    let (_repo, cmd) = test_setup!();

    cmd.run(&["add", "first"]).assert_success();
    cmd.run(&["add", "second"]).assert_success();

    let result = cmd.run(&["git", "log", "--oneline", "-1"]);
    result.assert_success();
    assert_eq!(result.stdout().lines().count(), 1);
    assert!(result.stdout().contains("second"));
}

#[test]
fn bare_git_asks_for_arguments() {
    let (_repo, cmd) = test_setup!();

    let result = cmd.run(&["git"]);
    result.assert_failure();
    assert!(
        result.stderr().contains("git command requires arguments"),
        "stderr: {}",
        result.stderr()
    );
}

#[test]
fn git_arguments_are_not_read_as_task_filters() {
    let (_repo, cmd) = test_setup!();

    cmd.run(&["add", "first"]).assert_success();

    let result = cmd.run(&["git", "log", "--oneline", "--grep", "due:nonsense"]);
    result.assert_success();
    assert_eq!(result.stdout().trim(), "");

    let result = cmd.run(&["git", "log", "--grep", "due:today", "--grep", "due:friday"]);
    result.assert_success();
}
