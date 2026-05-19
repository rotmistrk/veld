//! GraphicLayer — a graphic positioned within a view.

use crate::geometry::Rect;

use super::Fit;
use super::Graphic;

/// A graphic layer positioned within a view. Read-only for backends.
/// Constructed only by framework internals (Buffer::add_graphic).
#[derive(Clone, Debug)]
pub struct GraphicLayer {
    rect: Rect,
    clip: Rect,
    graphic: Graphic,
    z_order: i16,
    opacity: u8,
    fit: Fit,
}

impl GraphicLayer {
    pub(crate) fn new(rect: Rect, clip: Rect, graphic: Graphic, z_order: i16, opacity: u8, fit: Fit) -> Self {
        Self {
            rect,
            clip,
            graphic,
            z_order,
            opacity,
            fit,
        }
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }
    pub fn clip(&self) -> Rect {
        self.clip
    }
    pub fn graphic(&self) -> &Graphic {
        &self.graphic
    }
    pub fn z_order(&self) -> i16 {
        self.z_order
    }
    pub fn opacity(&self) -> u8 {
        self.opacity
    }
    pub fn fit(&self) -> Fit {
        self.fit
    }
}
