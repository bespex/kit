//! The smallest app that speaks MCP: `cargo run --example echo`, used by `tests/mcp.rs`.

use std::sync::Arc;

use bespex_spexlet::mcp::{Server, serve};
use bespex_spexlet::tools::{For, Tool};
use serde_json::{Value, json};

fn main() -> Result<(), String> {
    let tool = |name, audience| Tool {
        name,
        description: "Says it again".into(),
        input: json!({ "type": "object", "properties": { "text": { "type": "string" } } }),
        reads: true,
        audience,
    };
    serve(Server {
        name: "echo",
        version: "0",
        instructions: "Says things again.".into(),
        tools: vec![tool("echo", For::Everyone), tool("secret", For::Family)],
        prompts: vec![],
        call: Arc::new(|_, args| match args.unwrap_or_default()["text"].take() {
            Value::String(text) => Ok(json!({ "text": text })),
            _ => Err("nothing to say".into()),
        }),
    })
}
