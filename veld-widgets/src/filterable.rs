/// Filtering capability for list views.
pub trait Filterable {
    /// Set the filter pattern. Items not matching are hidden.
    fn set_filter(&mut self, pattern: &str);
    /// Clear the filter (show all items).
    fn clear_filter(&mut self);
    /// Current filter pattern (empty = no filter).
    fn filter_pattern(&self) -> &str;
    /// Number of items currently visible (matching filter).
    fn visible_count(&self) -> usize;
    /// Map a visible index to the underlying item index.
    fn visible_to_item(&self, visible_index: usize) -> usize;
    /// Map an item index to visible index (None if filtered out).
    fn item_to_visible(&self, item_index: usize) -> Option<usize>;
}
