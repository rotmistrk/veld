//! Editor tools — MCP tools for editor integration.

mod apply_edit;
mod cursor_diag;
mod get_set_text;

pub use apply_edit::ApplyEditTool;
pub use cursor_diag::{GetCursorTool, GetDiagnosticsTool, SetCursorTool};
pub use get_set_text::{GetTextTool, SetTextTool};

use crate::tool::Tool;

/// All editor tools as a vec of boxed trait objects.
pub fn all_editor_tools() -> Vec<Box<dyn Tool>> {
    vec![
        Box::new(GetTextTool),
        Box::new(SetTextTool),
        Box::new(GetCursorTool),
        Box::new(SetCursorTool),
        Box::new(GetDiagnosticsTool),
        Box::new(ApplyEditTool),
    ]
}
