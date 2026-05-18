//! CloseResult — response from View::can_close() lifecycle hook.

/// Result of asking a view whether it can be closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseResult {
    /// View can be closed immediately.
    Close,
    /// View has unsaved changes; prompt the user first.
    NeedsSave,
    /// View refuses to close (e.g., active operation).
    Deny,
}
