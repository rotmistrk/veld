//! InlineEditResult — outcome of handling a key in the inline editor.

/// Result of handling a key in the inline editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineEditResult {
    /// Key consumed, editing continues.
    Continue,
    /// User pressed Enter — commit the buffer.
    Commit(String),
    /// User pressed Escape — cancel editing.
    Cancel,
}
