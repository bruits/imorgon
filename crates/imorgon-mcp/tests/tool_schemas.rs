use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Server {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: i64,
}

impl Server {
    fn start(repo: &std::path::Path) -> Self {
        // CI runners have no git identity, without which every commit -- and so every write -- fails.
        let mut child = Command::new(env!("CARGO_BIN_EXE_imorgon-mcp"))
            .env("IMORGON_GIT_REPO", repo)
            .env("XDG_CONFIG_HOME", "/nonexistent")
            .env("GIT_AUTHOR_NAME", "Test User")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "Test User")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("failed to spawn imorgon-mcp");

        let stdin = child.stdin.take().expect("no stdin");
        let stdout = BufReader::new(child.stdout.take().expect("no stdout"));

        let mut server = Server {
            child,
            stdin,
            stdout,
            next_id: 0,
        };

        server.request(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "test", "version": "0"},
            }),
        );
        server.notify("notifications/initialized");
        server
    }

    fn send(&mut self, message: Value) {
        writeln!(self.stdin, "{}", message).expect("failed to write to server");
        self.stdin.flush().expect("failed to flush");
    }

    fn notify(&mut self, method: &str) {
        self.send(json!({"jsonrpc": "2.0", "method": method}));
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        self.send(json!({
            "jsonrpc": "2.0",
            "id": self.next_id,
            "method": method,
            "params": params,
        }));

        let mut line = String::new();
        self.stdout
            .read_line(&mut line)
            .expect("server closed stdout");

        let response: Value = serde_json::from_str(&line)
            .unwrap_or_else(|e| panic!("server sent non-JSON on stdout: {e}\nline: {line}"));

        assert!(
            response.get("error").is_none(),
            "{method} failed: {response}"
        );

        response["result"].clone()
    }

    /// Surfaces the tool's own error text, which a bare missing-field assertion would hide.
    fn call_tool(&mut self, name: &str, arguments: Value) -> Value {
        let result = self.request("tools/call", json!({"name": name, "arguments": arguments}));

        assert!(
            result["isError"] != json!(true),
            "{name} returned an error: {}",
            result["content"][0]["text"]
        );

        result
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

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
