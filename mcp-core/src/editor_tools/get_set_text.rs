//! Editor tools — MCP tools that operate on the editor.

use serde_json::{json, Value};

use crate::tool::{Tool, ToolResult};

/// Tool: get_text — read text from a range in the active buffer.
pub struct GetTextTool;

impl Tool for GetTextTool {
    fn name(&self) -> &str {
        "get_text"
    }

    fn description(&self) -> &str {
        "Read text from the active editor buffer. Returns lines in the given range."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "start_line": {"type": "integer", "description": "Start line (0-indexed)"},
                "end_line": {"type": "integer", "description": "End line (exclusive)"}
            }
        })
    }

    fn execute(&self, _args: Value) -> ToolResult {
        ToolResult::error("not connected to editor")
    }
}

/// Tool: set_text — replace text in a range.
pub struct SetTextTool;

impl Tool for SetTextTool {
    fn name(&self) -> &str {
        "set_text"
    }

    fn description(&self) -> &str {
        "Replace text in the active buffer at the given range."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "start_line": {"type": "integer"},
                "start_col": {"type": "integer"},
                "end_line": {"type": "integer"},
                "end_col": {"type": "integer"},
                "text": {"type": "string", "description": "Replacement text"}
            },
            "required": ["start_line", "start_col", "end_line", "end_col", "text"]
        })
    }

    fn execute(&self, _args: Value) -> ToolResult {
        ToolResult::error("not connected to editor")
    }
}
