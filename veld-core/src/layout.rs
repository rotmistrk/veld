//! Layout trait and types — first-class geometry for groups.

use crate::geometry::{Point, Size};
use crate::style::{GlyphId, StyleId};

/// Size constraints a view advertises to its parent's layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeHint {
    pub min: Size,
    pub preferred: Size,
    pub max: Option<Size>,
    pub stretch: Stretch,
}

impl Default for SizeHint {
    fn default() -> Self {
        Self {
            min: Size { w: 1, h: 1 },
            preferred: Size { w: 20, h: 10 },
            max: None,
            stretch: Stretch::default(),
        }
    }
}

/// Weight for distributing extra space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub h: u16,
    pub v: u16,
}

impl Default for Stretch {
    fn default() -> Self {
        Self { h: 1, v: 1 }
    }
}

/// Orientation for lines and splits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

/// A line segment to be drawn by the group.
#[derive(Clone, Copy, Debug)]
pub struct LineSegment {
    pub orientation: Orientation,
    pub pos: i16,
    pub start: i16,
    pub end: i16,
    pub glyph_id: GlyphId,
    pub style_id: StyleId,
}

/// Computed geometry for one child slot.
#[derive(Clone, Copy, Debug, Default)]
pub struct SlotGeometry {
    pub origin: Point,
    pub size: Size,
}

/// Result of a layout computation.
pub struct LayoutResult {
    pub slots: Vec<SlotGeometry>,
    pub lines: Vec<LineSegment>,
}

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
