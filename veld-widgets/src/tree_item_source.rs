use crate::tree_node::TreeNode;

/// Data source for TreeView. Provides a flat list of visible nodes.
/// The source is responsible for maintaining the flattened view of the tree.
pub trait TreeItemSource: Send {
    /// Number of currently visible (flattened) nodes.
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Get node at visible index.
    fn node(&self, index: usize) -> &TreeNode;

    /// Get mutable node at visible index.
    fn node_mut(&mut self, index: usize) -> &mut TreeNode;

    /// Toggle expand/collapse at visible index. Returns true if state changed.
    fn toggle(&mut self, index: usize) -> bool;

    /// Expand node at visible index. Returns true if state changed.
    fn expand(&mut self, index: usize) -> bool;

    /// Collapse node at visible index. Returns true if state changed.
    fn collapse(&mut self, index: usize) -> bool;

    /// Find parent of node at visible index (None for root nodes).
    fn parent_of(&self, index: usize) -> Option<usize>;
}
