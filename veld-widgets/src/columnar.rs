use crate::sort_dir::SortDir;

/// Column management capability for table views.
pub trait Columnar {
    fn column_count(&self) -> usize;
    fn column_title(&self, col: usize) -> &str;
    fn column_width(&self, col: usize) -> u16;
    fn set_column_width(&mut self, col: usize, width: u16);
    fn sort_column(&self) -> Option<(usize, SortDir)>;
    fn set_sort(&mut self, col: usize, dir: SortDir);
}
