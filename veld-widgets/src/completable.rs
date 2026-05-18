//! Completable — completion capability for text input widgets.

/// Completion capability for text editors.
pub trait Completable {
    /// Trigger completion at current cursor position.
    fn complete(&mut self);
    /// Cycle to next completion candidate.
    fn next_completion(&mut self);
    /// Cycle to previous completion candidate.
    fn prev_completion(&mut self);
    /// Accept the currently highlighted completion.
    fn accept_completion(&mut self);
    /// Dismiss completion popup without accepting.
    fn dismiss_completions(&mut self);
    /// Whether completions are currently showing.
    fn is_completing(&self) -> bool;
    /// Number of current completion candidates.
    fn completion_count(&self) -> usize;
    /// Display text for completion at index.
    fn completion_display(&self, index: usize) -> &str;
    /// Index of currently highlighted candidate (None if none highlighted).
    fn selected_completion(&self) -> Option<usize>;
}
