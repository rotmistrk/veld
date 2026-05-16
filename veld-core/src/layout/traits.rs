use crate::geometry::Size;

use super::{LayoutResult, SizeHint};

/// Layout trait — computes child positions and line segments.
pub trait Layout: Send {
    /// Compute layout given available size and children's size hints.
    fn compute(&mut self, size: Size, hints: &[SizeHint]) -> LayoutResult;

    /// Position of separator at given index (for resize interaction).
    fn separator_at(&self, _index: usize) -> Option<i16> {
        None
    }

    /// Move separator to new position.
    fn move_separator(&mut self, _index: usize, _pos: i16) {}
}
