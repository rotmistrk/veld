//! DialogResult — outcome of a Dialog interaction.

/// Result emitted by Dialog through ParentHandle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogResult {
    /// Button at index was pressed.
    Button(usize),
    /// Dialog was cancelled (Esc).
    Cancelled,
}
