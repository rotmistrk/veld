//! TreeItemSource — data source trait for TreeView.
//!
//! Provides index-based access to tree node properties without
//! coupling to any concrete node struct.

/// Data source for TreeView. Index-based access to a flattened visible list.
/// The source maintains its own expand/collapse state and flattened view.
pub trait TreeItemSource: Send {
    /// Number of currently visible (flattened) nodes.
    fn visible_count(&self) -> usize;

    /// Label text for the node at visible index.
    fn label(&self, index: usize) -> &str;

    /// Indentation depth of the node at visible index.
    fn depth(&self, index: usize) -> usize;

    /// Whether the node at visible index can be expanded (has children).
    fn is_expandable(&self, index: usize) -> bool;

    /// Whether the node at visible index is currently expanded.
    fn is_expanded(&self, index: usize) -> bool;

    /// Toggle expand/collapse at visible index.
    fn toggle(&mut self, index: usize);

    /// Expand node at visible index.
    fn expand(&mut self, index: usize);

    /// Collapse node at visible index.
    fn collapse(&mut self, index: usize);

    /// Find parent of node at visible index (None for root nodes).
    fn parent_of(&self, index: usize) -> Option<usize>;
}
