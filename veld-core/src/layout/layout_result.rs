use super::{LineSegment, SlotGeometry};

/// Result of a layout computation.
pub struct LayoutResult {
    slots: Vec<SlotGeometry>,
    lines: Vec<LineSegment>,
}

impl LayoutResult {
    pub fn new(slots: Vec<SlotGeometry>, lines: Vec<LineSegment>) -> Self {
        Self { slots, lines }
    }

    pub fn slots(&self) -> &[SlotGeometry] {
        &self.slots
    }
    pub fn lines(&self) -> &[LineSegment] {
        &self.lines
    }
}
