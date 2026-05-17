/// Data source for TableView. Provides rows with cell values.
pub trait TableItems: Send {
    fn row_count(&self) -> usize;
    fn column_count(&self) -> usize;
    /// Cell value at (row, col).
    fn cell(&self, row: usize, col: usize) -> &str;
    /// Optional: set cell value. Returns false if read-only.
    fn set_cell(&mut self, row: usize, col: usize, value: String) -> bool {
        let _ = (row, col, value);
        false
    }
}
