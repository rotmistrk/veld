//! Compositable — read-only access to rendered output for compositing/backend.

use std::path::PathBuf;
use std::sync::Arc;

use crate::cell::Cell;
use crate::geometry::Rect;
use crate::region::Region;

/// How an image fits within its bounding rect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fit {
    /// Stretch to fill rect (ignore aspect ratio).
    #[default]
    Fill,
    /// Fit within rect preserving aspect ratio (letterbox).
    Contain,
    /// Fill rect preserving aspect ratio (crop overflow).
    Cover,
    /// Native size, clipped to rect.
    None,
}

/// Non-text visual content.
#[derive(Clone, Debug)]
pub enum Graphic {
    Rgba {
        width: u32,
        height: u32,
        data: Arc<Vec<u8>>,
    },
    Svg(Arc<String>),
    Sixel(Arc<Vec<u8>>),
    Cached(u64),
    File(PathBuf),
}

/// A graphic layer positioned within a view.
#[derive(Clone, Debug)]
pub struct GraphicLayer {
    /// Bounding box in cells (view-relative, translated during compositing).
    pub rect: Rect,
    /// Visible portion after clipping by parent bounds and sibling occlusion.
    pub clip: Rect,
    pub graphic: Graphic,
    pub z_order: i16,
    pub opacity: u8,
    pub fit: Fit,
}

/// Read-only access to rendered output. Used by parent for compositing
/// and by backend for flushing to terminal.
pub trait Compositable: Send {
    fn cells(&self) -> &[Cell];
    fn width(&self) -> u16;
    fn height(&self) -> u16;

    fn graphics(&self) -> &[GraphicLayer] {
        &[]
    }

    fn visible(&self) -> &Region;
}
