//! MCP Tool — registerable tool interface.

use serde_json::Value;

/// Result of a tool invocation.
#[derive(Clone, Debug)]
pub struct ToolResult {
    content: Vec<ToolContent>,
    is_error: bool,
}

/// Content block in a tool result.
#[derive(Clone, Debug)]
pub enum ToolContent {
    Text(String),
    Image { data: String, mime_type: String },
}

impl ToolResult {
    pub fn text(s: &str) -> Self {
        Self {
            content: vec![ToolContent::Text(s.to_string())],
            is_error: false,
        }
    }

    pub fn error(s: &str) -> Self {
        Self {
            content: vec![ToolContent::Text(s.to_string())],
            is_error: true,
        }
    }

    pub fn content(&self) -> &[ToolContent] {
        &self.content
    }
    pub fn is_error(&self) -> bool {
        self.is_error
    }
}

/// A tool that can be invoked via MCP.
pub trait Tool: Send + Sync {
    /// Tool name (e.g., "read_file", "write_todo").
    fn name(&self) -> &str;
    /// JSON schema for input parameters.
    fn input_schema(&self) -> Value;
    /// Human-readable description.
    fn description(&self) -> &str;
    /// Execute the tool with given arguments.
    fn execute(&self, args: Value) -> ToolResult;
}

/// Registry of available tools.
pub trait ToolRegistry: Send + Sync {
    fn register(&mut self, tool: Box<dyn Tool>);
    fn find(&self, name: &str) -> Option<&dyn Tool>;
    fn list(&self) -> Vec<&dyn Tool>;
}
