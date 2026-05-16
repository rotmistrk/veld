use crate::geometry::Size;

use super::Stretch;

/// Size constraints a view advertises to its parent's layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeHint {
    min: Size,
    preferred: Size,
    max: Option<Size>,
    stretch: Stretch,
}

impl SizeHint {
    pub fn new(min: Size, preferred: Size, max: Option<Size>, stretch: Stretch) -> Self {
        Self {
            min,
            preferred,
            max,
            stretch,
        }
    }

    pub fn min(&self) -> Size {
        self.min
    }
    pub fn preferred(&self) -> Size {
        self.preferred
    }
    pub fn max(&self) -> Option<Size> {
        self.max
    }
    pub fn stretch(&self) -> Stretch {
        self.stretch
    }
}

impl Default for SizeHint {
    fn default() -> Self {
        Self {
            min: Size::new(1, 1),
            preferred: Size::new(20, 10),
            max: None,
            stretch: Stretch::default(),
        }
    }
}
