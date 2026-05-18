//! TabOrder trait — pluggable tab ordering strategy.

/// Tab ordering strategy. Determines how tabs reorder on activation.
pub trait TabOrder: Send {
    /// Reorder after a tab is activated.
    fn on_activate(&mut self, order: &mut Vec<usize>, activated_idx: usize);
    /// Where to insert a new tab (returns index in order vec).
    fn insert_position(&self, order: &[usize]) -> usize;
}
