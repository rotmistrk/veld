use crate::completion::Completion;

/// Completion provider. Token-aware — receives full input + cursor.
/// Must be Send+Sync for async use.
pub trait Completer: Send + Sync {
    /// Synchronous completion (for fast/local sources).
    fn complete(&self, input: &str, cursor: usize) -> Vec<Completion>;
}
