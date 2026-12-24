//! The MCP server as an assistant meets it: a child, one message per line.
#![cfg(feature = "mcp")]

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn example() -> PathBuf {
    // Cargo builds the examples next to the tests.
    let test = std::env::current_exe().unwrap();
    let found = test.ancestors().map(|d| d.join("examples/echo"));
    found
        .into_iter()
        .find(|p| p.is_file())
        .expect("cargo builds it")
}

#[test]
fn an_assistant_sees_and_calls_only_what_is_meant_for_it() {
    let mut app = Command::new(example())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = app.stdin.take().unwrap();
    let mut lines = BufReader::new(app.stdout.take().unwrap()).lines();
    let mut ask = |id: u64, method: &str, params: Value| -> Value {
        let ask = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        writeln!(input, "{ask}").unwrap();
        if id == 1 {
            let ready = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
            writeln!(input, "{ready}").unwrap();
        }
        let answer: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
        assert_eq!(answer["id"], id);
        answer["result"].clone()
    };
    let hello = json!({ "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": { "name": "test", "version": "0" } });
    assert_eq!(ask(1, "initialize", hello)["serverInfo"]["name"], "echo");
    let tools = ask(2, "tools/list", json!({}));
    assert_eq!(tools["tools"].as_array().unwrap().len(), 1);
    assert_eq!(tools["tools"][0]["name"], "echo");
    let mut call = |id, name: &str, args: Value| {
        let answer = ask(id, "tools/call", json!({ "name": name, "arguments": args }));
        let text = answer["content"][0]["text"].as_str().unwrap().to_string();
        (answer["isError"] == true, text)
    };
    let (failed, text) = call(3, "echo", json!({ "text": "hi" }));
    assert!(!failed && text.contains("\"hi\""), "{text}");
    assert_eq!(call(4, "echo", json!({})), (true, "nothing to say".into()));
    let secret = call(5, "secret", json!({ "text": "hi" }));
    assert_eq!(secret, (true, "there is no tool secret".into()));
    drop(input);
    assert!(app.wait().unwrap().success());
}
