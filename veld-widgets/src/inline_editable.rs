/// Inline editing capability for list views.
pub trait InlineEditable {
    /// Begin editing the item at the given index.
    fn begin_edit(&mut self, index: usize);
    /// Commit the current edit (replace item with editor content).
    fn commit_edit(&mut self);
    /// Cancel the current edit (discard changes).
    fn cancel_edit(&mut self);
    /// Whether an inline editor is currently active.
    fn is_editing(&self) -> bool;
    /// The current editor text (None if not editing).
    fn edit_value(&self) -> Option<&str>;
    /// The index being edited (None if not editing).
    fn editing_index(&self) -> Option<usize>;
}
