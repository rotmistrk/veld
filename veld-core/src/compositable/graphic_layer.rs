//! GraphicLayer — trait for positioned graphics in the compositing tree.

use crate::geometry::Rect;

use super::Fit;
use super::Graphic;

/// A positioned graphic layer. Read-only for backends.
pub trait GraphicLayer: Send {
    fn rect(&self) -> Rect;
    fn clip(&self) -> Rect;
    fn graphic(&self) -> &Graphic;
    fn z_order(&self) -> i16;
    fn opacity(&self) -> u8;
    fn fit(&self) -> Fit;
}
