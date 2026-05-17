/// History navigation capability for text editors.
pub trait Navigable {
    /// Navigate to previous history entry (up arrow).
    fn navigate_up(&mut self);
    /// Navigate to next history entry (down arrow).
    fn navigate_down(&mut self);
    /// Commit current text to history.
    fn commit_to_history(&mut self);
    /// Whether navigation is currently active (browsing history).
    fn is_navigating(&self) -> bool;
    /// Cancel navigation, restore original text.
    fn cancel_navigation(&mut self);
}
