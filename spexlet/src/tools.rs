//! What an app offers, described once as in MCP: name, description, JSON Schema of the arguments.
//! The siblings ask for the list over the socket (`tools`) and call by name (`call`); assistants of
//! others get the part meant for them over `<app> mcp`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The two requests every app answers, next to its own ones.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "cmd")]
pub enum Request {
    /// The list of tools.
    Tools,
    /// Call one.
    Call {
        name: String,
        #[serde(default)]
        arguments: Value,
    },
}

/// Who may call a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum For {
    /// Also assistants of others.
    Everyone,
    /// Only the siblings: they ask the user before anything changes.
    Family,
}

#[derive(Debug, Clone)]
pub struct Tool {
    pub name: &'static str,
    pub description: String,
    /// JSON Schema of the arguments, an object.
    pub input: Value,
    /// It changes nothing.
    pub reads: bool,
    pub audience: For,
}

impl Tool {
    /// As MCP lists it.
    pub fn describe(&self) -> Value {
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": self.input,
            "annotations": { "readOnlyHint": self.reads },
        })
    }
}

/// The list as the siblings get it: every tool.
pub fn list(tools: &[Tool]) -> Value {
    tools.iter().map(Tool::describe).collect()
}

/// Those for assistants of others.
pub fn for_everyone(tools: &[Tool]) -> Vec<Tool> {
    let open = |t: &&Tool| t.audience == For::Everyone;
    tools.iter().filter(open).cloned().collect()
}
