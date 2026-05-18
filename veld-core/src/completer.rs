//! Completer — completion provider trait with sync and async paths.

use crate::completion::Completion;

/// Completion provider. Must be Send+Sync for shared ownership (Arc<dyn Completer>).
pub trait Completer: Send + Sync {
    /// Synchronous completions (commands, paths, static lists).
    /// Called on every keystroke — must be fast.
    fn complete(&self, input: &str, cursor: usize) -> Vec<Completion>;

    /// Start async completion. Returns immediately.
    /// Results delivered later via `reply` callback.
    /// The callback posts results back through ParentHandle + Waker.
    fn complete_async(&self, _input: &str, _cursor: usize, _reply: Box<dyn FnOnce(Vec<Completion>) + Send>) {
        // Default: no async completions.
    }

    /// Whether this completer has async capabilities.
    fn is_async(&self) -> bool {
        false
    }
}
