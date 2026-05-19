//! Compositable — read-only access to rendered output for compositing/backend.

mod fit;
mod graphic;
mod graphic_layer;
mod traits;

pub use fit::Fit;
pub use graphic::Graphic;
pub(crate) use graphic_layer::GraphicEntry;
pub use graphic_layer::GraphicLayer;
pub use traits::Compositable;
