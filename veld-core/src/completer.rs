//! Completer — completion provider trait using visitor pattern.

/// Visitor that receives completion candidates from a Completer.
/// Framework provides its own impl; apps never construct framework types.
pub trait CompletionVisitor {
    /// Called once per candidate.
    fn visit(&mut self, text: &str, display: &str, detail: Option<&str>, replace_start: usize, replace_end: usize);
}

/// Callback for async completion results.
pub type AsyncReply = Box<dyn FnOnce(&mut dyn CompletionVisitor) + Send>;

/// Completion provider. Must be Send+Sync for shared ownership.
pub trait Completer: Send + Sync {
    /// Synchronous completions. Calls visitor.visit() for each candidate.
    fn complete(&self, input: &str, cursor: usize, visitor: &mut dyn CompletionVisitor);

    /// Start async completion. Returns immediately.
    fn complete_async(&self, _input: &str, _cursor: usize, _reply: AsyncReply) {}

    /// Whether this completer has async capabilities.
    fn is_async(&self) -> bool {
        false
    }
}
