//! Compositable — read-only access to rendered output for compositing/backend.

mod fit;
mod graphic;
mod graphic_layer;
mod traits;

pub use fit::Fit;
pub use graphic::Graphic;
pub use graphic_layer::GraphicLayer;
pub(crate) use graphic_layer::GraphicLayerData;
pub use traits::Compositable;
