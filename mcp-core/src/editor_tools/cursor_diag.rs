//! Cursor and diagnostics tools.

use serde_json::{json, Value};

use crate::tool::{Tool, ToolResult};

/// Tool: get_cursor — return current cursor position.
pub struct GetCursorTool;

impl Tool for GetCursorTool {
    fn name(&self) -> &str {
        "get_cursor"
    }

    fn description(&self) -> &str {
        "Get the current cursor position (line, column) in the active buffer."
    }

    fn input_schema(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }

    fn execute(&self, _args: Value) -> ToolResult {
        ToolResult::error("not connected to editor")
    }
}

/// Tool: set_cursor — move cursor to a position.
pub struct SetCursorTool;

impl Tool for SetCursorTool {
    fn name(&self) -> &str {
        "set_cursor"
    }

    fn description(&self) -> &str {
        "Move the cursor to the given line and column."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "line": {"type": "integer"},
                "col": {"type": "integer"}
            },
            "required": ["line", "col"]
        })
    }

    fn execute(&self, _args: Value) -> ToolResult {
        ToolResult::error("not connected to editor")
    }
}

/// Tool: get_diagnostics — return current diagnostics.
pub struct GetDiagnosticsTool;

impl Tool for GetDiagnosticsTool {
    fn name(&self) -> &str {
        "get_diagnostics"
    }

    fn description(&self) -> &str {
        "Get all diagnostics (errors, warnings) for the active buffer."
    }

    fn input_schema(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }

    fn execute(&self, _args: Value) -> ToolResult {
        ToolResult::error("not connected to editor")
    }
}
