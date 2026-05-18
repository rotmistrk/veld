//! ApplyEdit tool — batch text edits.

use serde_json::{json, Value};

use crate::tool::{Tool, ToolResult};

/// Tool: apply_edit — apply a structured edit (insert, delete, replace).
pub struct ApplyEditTool;

impl Tool for ApplyEditTool {
    fn name(&self) -> &str {
        "apply_edit"
    }

    fn description(&self) -> &str {
        "Apply a text edit to the active buffer. Supports insert, delete, and replace."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "edits": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "start_line": {"type": "integer"},
                            "start_col": {"type": "integer"},
                            "end_line": {"type": "integer"},
                            "end_col": {"type": "integer"},
                            "text": {"type": "string"}
                        },
                        "required": ["start_line", "start_col", "end_line", "end_col", "text"]
                    }
                }
            },
            "required": ["edits"]
        })
    }

    fn execute(&self, _args: Value) -> ToolResult {
        ToolResult::error("not connected to editor")
    }
}
