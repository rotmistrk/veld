use crate::compositable::Compositable;
use crate::geometry::{Point, Size};

use super::Drawable;

/// Combined trait for the buffer owned by Leaf/GroupCore.
/// Provides drawing (write), compositing (read), and lifecycle (resize/blit).
/// Buffer implements this. Future variants (AnimatedBuffer, etc.) can too.
pub trait ViewBuffer: Drawable + Compositable {
    /// Resize the buffer to new dimensions.
    fn resize(&mut self, size: Size);

    /// Blit another compositable's cells into this buffer at offset.
    fn blit(&mut self, src: &dyn Compositable, origin: Point);
}
