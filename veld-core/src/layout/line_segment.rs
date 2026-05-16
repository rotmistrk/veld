use crate::style::{GlyphId, StyleId};

use super::Orientation;

/// A line segment to be drawn by the group.
#[derive(Clone, Copy, Debug)]
pub struct LineSegment {
    orientation: Orientation,
    pos: i16,
    start: i16,
    end: i16,
    glyph_id: GlyphId,
    style_id: StyleId,
}

impl LineSegment {
    pub fn new(orientation: Orientation, pos: i16, start: i16, end: i16, glyph_id: GlyphId, style_id: StyleId) -> Self {
        Self {
            orientation,
            pos,
            start,
            end,
            glyph_id,
            style_id,
        }
    }

    pub fn orientation(&self) -> Orientation {
        self.orientation
    }
    pub fn pos(&self) -> i16 {
        self.pos
    }
    pub fn start(&self) -> i16 {
        self.start
    }
    pub fn end(&self) -> i16 {
        self.end
    }
    pub fn glyph_id(&self) -> GlyphId {
        self.glyph_id
    }
    pub fn style_id(&self) -> StyleId {
        self.style_id
    }
}
