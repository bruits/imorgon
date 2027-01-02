use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

pub struct Server {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: i64,
}

impl Server {
    pub fn start(repo: &std::path::Path) -> Self {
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

    pub fn request(&mut self, method: &str, params: Value) -> Value {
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
    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Value {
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
