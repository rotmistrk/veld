/// Item source for ListView.
pub trait ListItems: Send {
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Render item at index into a single line string.
    fn render_item(&self, index: usize) -> String;
}
