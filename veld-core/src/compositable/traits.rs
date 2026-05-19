use crate::cell::Cell;
use crate::region::Region;

use super::GraphicLayer;

/// Read-only access to rendered output. Used by parent for compositing
/// and by backend for flushing to terminal.
pub trait Compositable: Send {
    fn cells(&self) -> &[Cell];
    fn width(&self) -> u16;
    fn height(&self) -> u16;

    fn graphics(&self) -> &[Box<dyn GraphicLayer>] {
        &[]
    }

    fn visible(&self) -> &Region;
}
