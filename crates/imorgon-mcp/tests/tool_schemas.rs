mod common;

use common::Server;
use serde_json::{Value, json};

/// A schema that is merely permissive makes strict clients reject the whole tool list.
fn assert_object_schema(tool: &str, field: &str, schema: &Value) {
    assert_eq!(
        schema.get("type").and_then(Value::as_str),
        Some("object"),
        "{tool}.{field} must be an object schema, got: {schema}"
    );
    assert!(
        schema.get("properties").is_some(),
        "{tool}.{field} must declare properties, got: {schema}"
    );
}

#[test]
fn every_tool_declares_a_client_usable_schema() {
    let repo = tempfile::tempdir().expect("failed to create temp dir");
    let mut server = Server::start(repo.path());

    let result = server.request("tools/list", json!({}));
    let tools = result["tools"].as_array().expect("tools is not an array");

    assert!(!tools.is_empty(), "server exposed no tools");

    for tool in tools {
        let name = tool["name"].as_str().expect("tool has no name");

        assert!(
            tool.get("description")
                .and_then(Value::as_str)
                .is_some_and(|d| !d.is_empty()),
            "{name} has no description"
        );

        assert_object_schema(name, "inputSchema", &tool["inputSchema"]);

        if let Some(output) = tool.get("outputSchema") {
            assert_object_schema(name, "outputSchema", output);
        }
    }
}

#[test]
fn tools_that_return_collections_produce_structured_output() {
    let repo = tempfile::tempdir().expect("failed to create temp dir");
    let mut server = Server::start(repo.path());

    server.call_tool(
        "add_task",
        json!({"summary": "Alpha", "project": "blog", "tags": ["writing"]}),
    );

    let projects = server.call_tool("list_projects", json!({}));
    let projects = &projects["structuredContent"];
    assert_eq!(projects["count"], 1, "expected one project: {projects}");
    assert_eq!(projects["projects"][0]["name"], "blog");

    let tags = server.call_tool("list_tags", json!({}));
    let tags = &tags["structuredContent"];
    assert_eq!(tags["count"], 1, "expected one tag: {tags}");
    assert_eq!(tags["tags"][0], "writing");
}

#[test]
fn a_task_can_be_addressed_by_uuid_prefix() {
    let repo = tempfile::tempdir().expect("failed to create temp dir");
    let mut server = Server::start(repo.path());

    let created = server.call_tool("add_task", json!({"summary": "Find me"}));
    let uuid = created["structuredContent"]["uuid"]
        .as_str()
        .expect("no uuid in add_task output")
        .to_string();

    let fetched = server.call_tool("get_task", json!({"task": &uuid[..8]}));

    assert_eq!(fetched["structuredContent"]["summary"], "Find me");
}

#[test]
fn an_unknown_task_is_a_tool_error_not_a_protocol_error() {
    let repo = tempfile::tempdir().expect("failed to create temp dir");
    let mut server = Server::start(repo.path());

    let result = server.request(
        "tools/call",
        json!({"name": "get_task", "arguments": {"task": "99999"}}),
    );

    assert_eq!(result["isError"], true, "expected a tool error: {result}");
}

#[test]
fn an_agent_can_only_name_setups_the_user_configured() {
    let repo = tempfile::tempdir().expect("failed to create temp dir");
    let mut server = Server::start(repo.path());

    let refused = server.request(
        "tools/call",
        json!({"name": "add_task", "arguments": {"summary": "Sneaky", "setup": "rm -rf ~"}}),
    );
    assert_eq!(refused["isError"], true, "expected a refusal: {refused}");

    let added = server.call_tool("add_task", json!({"summary": "Quiet", "setup": "none"}));
    assert_eq!(added["structuredContent"]["setup"], "none");
}
