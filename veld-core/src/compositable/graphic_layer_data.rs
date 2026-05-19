//! GraphicLayerData — framework-internal concrete GraphicLayer impl.

use crate::geometry::Rect;

use super::{Fit, Graphic, GraphicLayer};

/// Concrete graphic layer. Only Buffer constructs this.
#[derive(Clone, Debug)]
pub(crate) struct GraphicLayerData {
    rect: Rect,
    clip: Rect,
    graphic: Graphic,
    z_order: i16,
    opacity: u8,
    fit: Fit,
}

impl GraphicLayerData {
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
}

impl GraphicLayer for GraphicLayerData {
    fn rect(&self) -> Rect {
        self.rect
    }
    fn clip(&self) -> Rect {
        self.clip
    }
    fn graphic(&self) -> &Graphic {
        &self.graphic
    }
    fn z_order(&self) -> i16 {
        self.z_order
    }
    fn opacity(&self) -> u8 {
        self.opacity
    }
    fn fit(&self) -> Fit {
        self.fit
    }
}
