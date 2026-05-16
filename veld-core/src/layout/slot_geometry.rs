use crate::geometry::{Point, Size};

/// Computed geometry for one child slot.
#[derive(Clone, Copy, Debug, Default)]
pub struct SlotGeometry {
    origin: Point,
    size: Size,
}

impl SlotGeometry {
    pub fn new(origin: Point, size: Size) -> Self {
        Self { origin, size }
    }

    pub fn origin(&self) -> Point {
        self.origin
    }
    pub fn size(&self) -> Size {
        self.size
    }
}
