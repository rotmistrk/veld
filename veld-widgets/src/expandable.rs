/// Tree expand/collapse capability.
pub trait Expandable {
    fn is_expanded(&self, index: usize) -> bool;
    fn toggle(&mut self, index: usize);
    fn expand(&mut self, index: usize);
    fn collapse(&mut self, index: usize);
    fn depth(&self, index: usize) -> u16;
    fn has_children(&self, index: usize) -> bool;
}
