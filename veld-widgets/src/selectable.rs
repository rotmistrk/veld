/// Selection capability for text editors.
pub trait Selectable {
    /// Current selection range (start byte, end byte). None if no selection.
    fn selection(&self) -> Option<(usize, usize)>;
    /// Set selection range.
    fn select_range(&mut self, start: usize, end: usize);
    /// Clear selection without deleting text.
    fn clear_selection(&mut self);
    /// Get the selected text slice.
    fn selected_text(&self) -> &str;
    /// Delete the selected text and clear selection.
    fn delete_selection(&mut self);
    /// Cut: delete selection and return the deleted text.
    fn cut(&mut self) -> String;
    /// Copy: return selected text without deleting.
    fn copy(&self) -> String;
    /// Paste: replace selection (or insert at cursor) with text.
    fn paste(&mut self, text: &str);
    /// Select all text.
    fn select_all(&mut self);
}
