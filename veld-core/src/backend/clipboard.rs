/// System clipboard abstraction.
///
/// Implementations:
/// - Terminal: OSC 52 (works through tmux/ssh/screen)
/// - X11: CLIPBOARD/PRIMARY selections
/// - Aqua: NSPasteboard
/// - iOS: UIPasteboard
pub trait Clipboard: Send + Sync {
    /// Get clipboard contents. None if empty or unavailable.
    fn get(&self) -> Option<String>;
    /// Set clipboard contents.
    fn set(&self, content: &str);
}
