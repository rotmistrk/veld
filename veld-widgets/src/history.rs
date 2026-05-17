/// History storage backend. Configurable — users provide their own impl.
pub trait History: Send {
    /// All entries (oldest first).
    fn entries(&self) -> &[String];
    /// Add an entry. Implementations may deduplicate or limit size.
    fn push(&mut self, entry: String);
    /// Search entries matching prefix (newest first).
    fn search(&self, prefix: &str) -> Vec<&str>;
    /// Number of entries.
    fn len(&self) -> usize;
    /// Whether the history is empty.
    fn is_empty(&self) -> bool;
}
