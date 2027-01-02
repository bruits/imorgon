mod common;

use common::Server;
use serde_json::json;
use std::collections::HashSet;
use std::sync::Barrier;

#[test]
fn simultaneous_writers_all_succeed_with_their_own_commit_and_id() {
    const WRITERS: usize = 8;
    let repo = tempfile::tempdir().expect("failed to create temp dir");
    let mut servers: Vec<Server> = (0..WRITERS).map(|_| Server::start(repo.path())).collect();
    let together = Barrier::new(WRITERS);

    let ids: HashSet<i64> = std::thread::scope(|scope| {
        let writers: Vec<_> = servers
            .iter_mut()
            .enumerate()
            .map(|(n, server)| {
                let together = &together;
                scope.spawn(move || {
                    together.wait();
                    let task =
                        server.call_tool("add_task", json!({"summary": format!("task {n}")}));
                    task["structuredContent"]["id"].as_i64().expect("no id")
                })
            })
            .collect();
        writers.into_iter().map(|w| w.join().unwrap()).collect()
    });

    assert_eq!(ids.len(), WRITERS, "ids were reused: {ids:?}");

    let commits = std::process::Command::new("git")
        .args(["-C", &repo.path().to_string_lossy()])
        .args(["rev-list", "--count", "HEAD"])
        .output()
        .expect("failed to run git");
    assert_eq!(
        String::from_utf8_lossy(&commits.stdout).trim(),
        WRITERS.to_string()
    );
}

#[test]
fn only_one_of_several_simultaneous_claims_wins() {
    const AGENTS: usize = 8;
    let repo = tempfile::tempdir().expect("failed to create temp dir");
    let mut servers: Vec<Server> = (0..AGENTS).map(|_| Server::start(repo.path())).collect();
    let task = servers[0].call_tool("add_task", json!({"summary": "wanted"}));
    let uuid = task["structuredContent"]["uuid"].as_str().expect("no uuid");
    let together = Barrier::new(AGENTS);

    let winners: Vec<String> = std::thread::scope(|scope| {
        let claims: Vec<_> = servers
            .iter_mut()
            .enumerate()
            .map(|(n, server)| {
                let together = &together;
                scope.spawn(move || {
                    let name = format!("agent {n}");
                    together.wait();
                    let result = server.request(
                        "tools/call",
                        json!({"name": "claim_task", "arguments": {"task": uuid, "claimed_by": name}}),
                    );
                    (result["isError"] != json!(true)).then_some(name)
                })
            })
            .collect();
        claims
            .into_iter()
            .filter_map(|c| c.join().unwrap())
            .collect()
    });

    assert_eq!(winners.len(), 1, "expected one winner: {winners:?}");

    let task = servers[0].call_tool("get_task", json!({"task": uuid}));
    assert_eq!(task["structuredContent"]["claimed_by"], winners[0]);
}
