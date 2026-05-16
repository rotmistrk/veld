use crate::geometry::{Point, Size};

use super::{Layout, LayoutResult, SizeHint, SlotGeometry};

/// Absolute positioning layout. Each child has a fixed origin.
pub struct FixedLayout {
    origins: Vec<Point>,
}

impl FixedLayout {
    pub fn new(origins: Vec<Point>) -> Self {
        Self { origins }
    }

    pub fn origins(&self) -> &[Point] {
        &self.origins
    }
}

impl Layout for FixedLayout {
    fn compute(&mut self, _size: Size, hints: &[SizeHint]) -> LayoutResult {
        let slots: Vec<SlotGeometry> = hints
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let origin = self.origins.get(i).copied().unwrap_or_else(|| Point::new(0, 0));
                SlotGeometry::new(origin, h.preferred())
            })
            .collect();
        LayoutResult::new(slots, Vec::new())
    }
}
