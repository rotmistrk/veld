use super::TreeNode;

/// Data source for TreeTableView. Extends tree nodes with column data.
pub trait TreeTableSource: Send {
    /// Number of visible (flattened) nodes.
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Get tree node at flat index.
    fn node(&self, index: usize) -> &TreeNode;
    /// Get mutable tree node.
    fn node_mut(&mut self, index: usize) -> &mut TreeNode;
    /// Toggle expand/collapse. Returns true if changed.
    fn toggle(&mut self, index: usize) -> bool;
    /// Expand node.
    fn expand(&mut self, index: usize) -> bool;
    /// Collapse node.
    fn collapse(&mut self, index: usize) -> bool;
    /// Parent of node (None for roots).
    fn parent_of(&self, index: usize) -> Option<usize>;
    /// Number of extra columns (beyond the tree column).
    fn extra_column_count(&self) -> usize;
    /// Cell value for extra column at (row, col). col is 0-based extra column index.
    fn cell(&self, row: usize, col: usize) -> &str;
}
