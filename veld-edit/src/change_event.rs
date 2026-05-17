//! Change events — notifications when buffer content changes.

use super::decoration::TextRange;

/// A notification that buffer content has changed.
#[derive(Clone, Debug)]
pub struct ChangeEvent {
    range: TextRange,
    new_text: String,
    version: u64,
}

impl ChangeEvent {
    /// Create a new change event.
    pub fn new(range: TextRange, new_text: &str, version: u64) -> Self {
        Self {
            range,
            new_text: new_text.to_owned(),
            version,
        }
    }

    /// The range that was replaced.
    pub fn range(&self) -> &TextRange {
        &self.range
    }

    /// The new text that replaced the range.
    pub fn new_text(&self) -> &str {
        &self.new_text
    }

    /// The buffer version after this change.
    pub fn version(&self) -> u64 {
        self.version
    }
}

/// Listener for buffer changes (LSP, dirty tracking, etc.).
pub trait ChangeListener: Send {
    /// Called when the buffer content changes.
    fn on_change(&mut self, event: &ChangeEvent);
}
