mod common;

use serde_json::Value;

fn claimant(cmd: &common::TestCmd) -> String {
    let result = cmd.run(&["show-open"]);
    result.assert_success();
    let tasks: Value = serde_json::from_str(&result.stdout()).expect("not JSON");
    tasks[0]["claimed_by"]
        .as_str()
        .expect("no claimed_by")
        .to_string()
}

#[test]
fn a_claimed_task_cannot_be_claimed_again_until_released() {
    let (_repo, cmd) = test_setup!();
    cmd.run(&["add", "one"]).assert_success();

    cmd.run(&["claim", "1", "first", "agent"]).assert_success();
    assert_eq!(claimant(&cmd), "first agent");

    let refused = cmd.run(&["claim", "1", "first", "agent"]);
    refused.assert_failure();
    assert!(refused.stderr().contains("already claimed by first agent"));

    cmd.run(&["release", "1", "half", "done"]).assert_success();
    assert_eq!(claimant(&cmd), "");
    assert!(cmd.run(&["show-open"]).stdout().contains("half done"));

    cmd.run(&["claim", "1", "second"]).assert_success();
    assert_eq!(claimant(&cmd), "second");
}

#[test]
fn claiming_requires_a_name() {
    let (_repo, cmd) = test_setup!();
    cmd.run(&["add", "one"]).assert_success();

    cmd.run(&["claim", "1"]).assert_failure();
    assert_eq!(claimant(&cmd), "");
}

#[test]
fn releasing_an_unclaimed_task_fails() {
    let (_repo, cmd) = test_setup!();
    cmd.run(&["add", "one"]).assert_success();

    cmd.run(&["release", "1"]).assert_failure();
}

#[test]
fn a_claim_survives_edits_and_ends_when_the_task_is_resolved() {
    let (_repo, cmd) = test_setup!();
    cmd.run(&["add", "one"]).assert_success();
    cmd.run(&["claim", "1", "agent"]).assert_success();

    cmd.run(&["modify", "1", "+urgent"]).assert_success();
    assert_eq!(claimant(&cmd), "agent");

    let done = cmd.run(&["done", "1"]);
    done.assert_success();
    let tasks: Value = serde_json::from_str(&done.stdout()).expect("not JSON");
    assert_eq!(tasks[0]["claimed_by"], "");
}
