//! TreeTableSource — data source for TreeTableView (tree + columns).

/// Data source for TreeTableView. Extends tree with column data.
pub trait TreeTableSource: Send {
    /// Number of visible (flattened) nodes.
    fn visible_count(&self) -> usize;

    /// Label text for the node at visible index (tree column).
    fn label(&self, index: usize) -> &str;

    /// Indentation depth of the node at visible index.
    fn depth(&self, index: usize) -> usize;

    /// Whether the node can be expanded.
    fn is_expandable(&self, index: usize) -> bool;

    /// Whether the node is currently expanded.
    fn is_expanded(&self, index: usize) -> bool;

    /// Toggle expand/collapse.
    fn toggle(&mut self, index: usize);

    /// Expand node.
    fn expand(&mut self, index: usize);

    /// Collapse node.
    fn collapse(&mut self, index: usize);

    /// Parent of node (None for roots).
    fn parent_of(&self, index: usize) -> Option<usize>;

    /// Number of extra columns (beyond the tree column).
    fn extra_column_count(&self) -> usize;

    /// Cell value for extra column at (row, col).
    fn cell(&self, row: usize, col: usize) -> &str;
}
